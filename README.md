# kit

The [GPUI](https://gpui.rs/) building blocks Boa and Civet share, so both apps look and behave
the same. Both apps' Tauri UIs used the same design (main.css `.dark`, the
13 px type scale, Geist / Geist Mono, shadcn/ui pieces); kit is that design
as GPUI code, extracted from Boa's port.

**Rule:** kit is app-agnostic. No Postgres or terminal code, no `boa-core`
dependency, no app names in strings. An app adds its own tokens, icons and
policy on top (see how `boa-app` does it below).

## What's in it

| Module | What |
|---|---|
| `theme` | the built-in colour themes (`THEMES`: the original main.css `.dark` as Default Dark, plus VS Code-style Dark Modern, Dark+, Light Modern, Light+, Monokai, Solarized, One Dark, Dracula, Nord, GitHub, Default Light), each a `Palette` with chrome tokens, `Syntax`, `EditorColors` and `Ansi`; `text::*` type scale, `radius::*`, fonts; `init` / `set(id)` install one onto gpui-component's `Theme` and refresh the windows; `picker::ThemePicker`, VS Code's "Color Theme" quick pick with live preview |
| `assets` | the Geist / Geist Mono TTFs (`load_fonts`), `Layered<AppEmbed>`: an app's embedded files over kit's and gpui-component's icons |
| `chrome` | `icon`, `tooltip`, `icon_button`, `menu_row`, `status_dot`, `kbd`, `vsep`, `WindowDrag`, traffic-lights inset |
| `checkbox` | gpui-component's `Checkbox` at its Tailwind size (`WithRem`) |
| `toasts` | `Toasts` model (keyed replace, TTL, max 5, actions) and `ToastsView` |
| `panel_resize` | side-panel resize handle and drag arithmetic (`Edge`, `ResizeDrag`); the app clamps and saves |
| `platform` | macOS wake / network-change events (`watch`), the `applicationShouldTerminate:` hook (`terminate::intercept`), `KeepAwake` (no idle sleep while it lives, like `caffeinate`). The only `unsafe` in kit, scoped and approved |
| `updater` (feature `updater`) | self-update from a tauri-plugin-updater style `latest.json` feed: `UpdaterConfig` (app name, User-Agent, env prefix), check / download / minisign verify / `.app` swap / relaunch, the `Updater` state machine. The app passes its feed URL, public key and version |
| `dev` (feature `dev`) | drive a window from a command file (`dev::input`); with `screenshot`, render it offscreen to a PNG (`dev::save_frame`). Never in release builds |

## Using it from an app

```rust
// At startup, before opening windows:
gpui_component::init(cx);
kit::assets::load_fonts(cx)?;
kit::theme::init(cx);          // or the app's theme::init, which calls it first

// Asset source: the app's RustEmbed type in front of kit's.
gpui_platform::application().with_assets(kit::assets::Layered::<AppAssets>::default())
```

Every window's root must be gpui-component's `Root` (dialogs, popovers and
menus need it). To switch themes, the app calls `kit::theme::set(id, cx)` and
rebuilds its own palette from the returned one (its tokens follow the
theme), and saves the id in its prefs. `kit::theme::picker::bind_keys(cx)` at
startup; the app opens a `ThemePicker` over the window and handles its
`Preview` / `Confirm` / `Cancel` events. Read colours with `kit::theme::ActivePalette`
(`cx.palette()`), or with an app palette that derefs to kit's, as Boa's
`theme::Palette` does to add its SQL editor tokens.

## Versions

GPUI and gpui-component are pinned with `=` in `Cargo.toml`,
and kit's public API uses their types: **an app must build against exactly
the versions kit does**, or the types won't match. Bump gpui, gpui_platform
and gpui-component together, in kit first, then in each app.

## Depending on it

Pin a [release](https://github.com/sharithg1/kit/releases) by its tag, and
the exact GPUI versions above:

```toml
[dependencies]
kit = { git = "https://github.com/sharithg1/kit", tag = "v0.1.0", features = ["updater"] }
```

An app that has kit in `[dev-dependencies]` too (for test-support features)
pins the same tag there. Cargo.lock records the commit the tag resolved to,
so a build never changes under an app until it bumps the tag.

To work on kit and an app side by side, point the app at a local checkout
in the app's `.cargo/config.toml` (keep it out of git):

```toml
[patch."https://github.com/sharithg1/kit"]
kit = { path = "../kit" }
```

Then land the kit change first, release it, and bump the app's `tag`.

## Releases

kit follows semver, pre-1.0 style: while the version is `0.x`, a breaking
change to the public API (a type or signature change, a gpui /
gpui-component bump) bumps the minor version (`0.1.3` → `0.2.0`), anything
else the patch version (`0.1.3` → `0.1.4`).

A release is a tag and its release notes; kit is a library, so apps fetch
the source at the tag and nothing is built or attached.

**Actions → Cut release → Run workflow** on `main`: pick `patch` / `minor` /
`major`, or type an exact version (e.g. `0.2.0-rc.1`); tick *dry run* to see
the bump without pushing. It runs `scripts/release.sh`, which bumps
`Cargo.toml` and `Cargo.lock`, commits "Release vX.Y.Z" on `main` and tags
it, then pushes both and publishes the GitHub release with generated notes.

From a laptop instead, on an up-to-date `main`:

```sh
scripts/release.sh 0.2.0            # --dry-run to preview
git push --atomic origin main v0.2.0
```

Pushing the tag runs `.github/workflows/release.yml`, which checks that the
tag matches `Cargo.toml` / `Cargo.lock` (`scripts/version.sh`) and is on
`main`, then publishes the release.

Then bump `tag = "…"` in each app (Cargo.toml's `[dependencies]` and
`[dev-dependencies]`) and run `cargo update -p kit`.

Never move or delete a published tag: apps' lockfiles point at its commit.

## Development

```sh
cargo fmt --all --check
cargo clippy --all-targets --locked -- -D warnings
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --all-features --locked
cargo deny --locked check licenses
```

CI (`.github/workflows/ci.yml`) runs all of these. macOS only (GPUI, the
platform hooks). Dependencies must stay MIT / Apache-2.0 / BSD-style or
unmodified MPL-2.0 (`deny.toml`). kit was extracted from Boa
(github.com/sharithg1/boa), which keeps its history up to the move.

## License

MIT, see [LICENSE](LICENSE).
