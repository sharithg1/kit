//! Keeping the Mac awake, like `caffeinate`: while a [`KeepAwake`] is
//! alive, macOS doesn't put the machine to sleep when it is idle.
//!
//! It is `NSProcessInfo`'s `beginActivityWithOptions:reason:` with
//! `NSActivityUserInitiated`: an IOKit power assertion
//! (`PreventUserIdleSystemSleep`, listed by `pmset -g assertions` with the
//! reason) that also keeps App Nap from throttling the app while it is in
//! the background. With `display`, the screen stays on too
//! (`NSActivityIdleDisplaySleepDisabled`, like `caffeinate -d`); without it
//! the display may sleep and the screen lock, while the system keeps running.
//!
//! Closing the lid still sleeps a laptop (unless it is on power with an
//! external display), as with `caffeinate`. The assertion belongs to the
//! process: macOS drops it if the app quits or crashes.
//!
//! `endActivity:` is the one `unsafe` call (its argument must be the token
//! `beginActivity…` returned), confined to the macOS `imp` module below
//! with a scoped `#[allow(unsafe_code)]`. Other platforms get a guard that
//! does nothing.

/// Keeps the Mac from idle sleep until dropped. Create and drop it on the
/// main thread (it is `!Send`).
#[derive(Debug)]
pub struct KeepAwake {
    #[cfg(target_os = "macos")]
    _activity: imp::Activity,
    #[cfg(not(target_os = "macos"))]
    _not_send: std::marker::PhantomData<*const ()>,
}

impl KeepAwake {
    /// Starts keeping the Mac awake. `reason` is what `pmset -g assertions`
    /// shows (say why, e.g. "Keep Mac Awake is on"); `display` keeps the
    /// screen on too.
    pub fn begin(reason: &str, display: bool) -> Self {
        #[cfg(target_os = "macos")]
        {
            Self {
                _activity: imp::Activity::begin(reason, display),
            }
        }
        #[cfg(not(target_os = "macos"))]
        {
            let _ = (reason, display);
            Self {
                _not_send: std::marker::PhantomData,
            }
        }
    }
}

#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
mod imp {
    use objc2::rc::Retained;
    use objc2::runtime::{NSObjectProtocol, ProtocolObject};
    use objc2_foundation::{NSActivityOptions, NSProcessInfo, NSString};

    /// The token of a running activity; ends it when dropped.
    pub struct Activity(Retained<ProtocolObject<dyn NSObjectProtocol>>);

    impl std::fmt::Debug for Activity {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("Activity")
        }
    }

    impl Activity {
        pub fn begin(reason: &str, screen_on: bool) -> Self {
            let mut options = NSActivityOptions::UserInitiated;
            if screen_on {
                options |= NSActivityOptions::IdleDisplaySleepDisabled;
            }
            let reason = NSString::from_str(reason);
            let token =
                NSProcessInfo::processInfo().beginActivityWithOptions_reason(options, &reason);
            tracing::info!(screen_on, "keeping the Mac awake");
            Self(token)
        }
    }

    impl Drop for Activity {
        fn drop(&mut self) {
            // SAFETY: `self.0` is the token `beginActivityWithOptions:reason:`
            // returned on the same (shared) process info, ended only here,
            // once: the "correct type" `endActivity:` requires.
            unsafe { NSProcessInfo::processInfo().endActivity(&self.0) };
            tracing::info!("letting the Mac sleep again");
        }
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::KeepAwake;

    /// The assertions `pmset` lists for this process.
    fn assertions() -> String {
        let out = std::process::Command::new("pmset")
            .args(["-g", "assertions"])
            .output()
            .expect("pmset");
        let pid = format!("pid {}(", std::process::id());
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .filter(|l| l.contains(&pid))
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn holds_a_sleep_assertion_until_dropped() {
        let reason = format!("kit test {}", std::process::id());
        let guard = KeepAwake::begin(&reason, false);
        let held = assertions();
        assert!(
            held.contains("PreventUserIdleSystemSleep") && held.contains(&reason),
            "no assertion while held: {held:?}"
        );
        assert!(!held.contains("PreventUserIdleDisplaySleep"), "{held:?}");
        drop(guard);
        assert!(!assertions().contains(&reason), "still held after drop");

        let guard = KeepAwake::begin(&reason, true);
        assert!(assertions().contains("PreventUserIdleDisplaySleep"));
        drop(guard);
        assert!(!assertions().contains(&reason));
    }
}
