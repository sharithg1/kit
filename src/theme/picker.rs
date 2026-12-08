//! The colour theme picker, like VS Code's "Preferences: Color Theme"
//! (⌘K ⌘T): a search field over the built-in themes, dark ones then light
//! ones. ↑ ↓ (or Tab ⇧Tab) move and preview the theme under the selection,
//! ⏎ or a click keeps it, Esc or a click outside goes back to the theme that
//! was on when the picker opened.
//!
//! The picker doesn't switch themes itself: an app's palette adds tokens of
//! its own, so the app does. It emits [`ThemePickerEvent`]s; the app owns
//! the open picker, applies [`ThemePickerEvent::Preview`] and
//! [`ThemePickerEvent::Cancel`] with its own `set`, saves on
//! [`ThemePickerEvent::Confirm`] and closes the picker on both. Draw it over
//! the whole window (it brings its own scrim) and focus it when it opens.
//! Call [`bind_keys`] once at startup.

use gpui::prelude::*;
use gpui::{
    App, Context, Entity, EventEmitter, FocusHandle, Focusable, Hsla, KeyBinding, MouseButton,
    ScrollHandle, SharedString, Subscription, Window, actions, div, px,
};
use gpui_component::input::{Input, InputEvent, InputState};

use super::{ActivePalette as _, Appearance, Palette, THEMES, ThemeInfo};
use crate::chrome::{IconName, icon};

/// The picker's key context (its search field is an `Input` inside it).
pub const KEY_CONTEXT: &str = "ThemePicker";

/// The search field's placeholder.
pub const PLACEHOLDER: &str = "Select Color Theme";

actions!(
    theme_picker,
    [
        /// Moves the selection down (wrapping) and previews that theme.
        SelectNext,
        /// Moves the selection up (wrapping) and previews that theme.
        SelectPrevious,
        /// Keeps the selected theme.
        Confirm,
        /// Goes back to the theme that was on when the picker opened.
        Cancel,
    ]
);

/// Binds ↑ ↓ Tab ⇧Tab ⏎ Esc in the picker, over its search field's own
/// arrows and enter. Call once at startup.
pub fn bind_keys(cx: &mut App) {
    let mut keys = Vec::new();
    for context in [&*format!("{KEY_CONTEXT} > Input"), KEY_CONTEXT] {
        let c = Some(context);
        keys.extend([
            KeyBinding::new("up", SelectPrevious, c),
            KeyBinding::new("down", SelectNext, c),
            KeyBinding::new("shift-tab", SelectPrevious, c),
            KeyBinding::new("tab", SelectNext, c),
            KeyBinding::new("ctrl-p", SelectPrevious, c),
            KeyBinding::new("ctrl-n", SelectNext, c),
            KeyBinding::new("enter", Confirm, c),
            KeyBinding::new("escape", Cancel, c),
        ]);
    }
    cx.bind_keys(keys);
}

/// What the picker asks the app to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemePickerEvent {
    /// Show this theme for now (the selection moved to it).
    Preview(&'static ThemeInfo),
    /// Keep this theme (save it) and close the picker.
    Confirm(&'static ThemeInfo),
    /// Go back to this theme, the one on when the picker opened, and close
    /// the picker.
    Cancel(&'static ThemeInfo),
}

/// The themes whose name contains every word of `query` (any case), in
/// [`THEMES`] order.
pub fn matches(query: &str) -> Vec<&'static ThemeInfo> {
    let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    THEMES
        .iter()
        .filter(|t| {
            let name = t.name.to_lowercase();
            let id = t.id;
            words.iter().all(|w| name.contains(w) || id.contains(w))
        })
        .collect()
}

/// The colour theme picker.
pub struct ThemePicker {
    input: Entity<InputState>,
    query: String,
    /// The theme on when the picker opened.
    original: &'static ThemeInfo,
    /// Index into [`matches`] of the query.
    selected: usize,
    scroll: ScrollHandle,
    /// For each listed theme, its child index in the list (headers count).
    child_ix: Vec<usize>,
    focus_handle: FocusHandle,
    _subscriptions: Vec<Subscription>,
}

impl std::fmt::Debug for ThemePicker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ThemePicker")
            .field("query", &self.query)
            .field("original", &self.original.id)
            .field("selected", &self.selected)
            .finish_non_exhaustive()
    }
}

impl EventEmitter<ThemePickerEvent> for ThemePicker {}

impl ThemePicker {
    /// A picker starting on the theme now installed.
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let original = cx.palette().theme;
        let input = cx.new(|cx| InputState::new(window, cx).placeholder(PLACEHOLDER));
        let subscription = cx.subscribe(&input, |this, input, event, cx| {
            if matches!(event, InputEvent::Change) {
                let query = input.read(cx).value().to_string();
                this.set_query_inner(query, cx);
            }
        });
        let selected = THEMES.iter().position(|t| t == original).unwrap_or(0);
        let scroll = ScrollHandle::new();
        Self {
            input,
            query: String::new(),
            original,
            selected,
            scroll,
            child_ix: Vec::new(),
            focus_handle: cx.focus_handle(),
            _subscriptions: vec![subscription],
        }
    }

    /// The search field (focus it when opening).
    pub fn input(&self) -> &Entity<InputState> {
        &self.input
    }

    /// The theme on when the picker opened.
    pub fn original(&self) -> &'static ThemeInfo {
        self.original
    }

    /// The listed themes, for the current query.
    pub fn listed(&self) -> Vec<&'static ThemeInfo> {
        matches(&self.query)
    }

    /// The selected theme, if any is listed.
    pub fn selected(&self) -> Option<&'static ThemeInfo> {
        let listed = self.listed();
        listed
            .get(self.selected.min(listed.len().saturating_sub(1)))
            .copied()
    }

    /// Types `query` into the search field (dev hooks, tests).
    pub fn set_query(&mut self, query: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.input
            .update(cx, |s, cx| s.set_value(query.to_owned(), window, cx));
        self.set_query_inner(query.to_owned(), cx);
    }

    fn set_query_inner(&mut self, query: String, cx: &mut Context<Self>) {
        if query == self.query {
            return;
        }
        // Keep the selected theme selected while it still matches.
        let was = self.selected();
        self.query = query;
        let listed = self.listed();
        self.selected = was
            .and_then(|w| listed.iter().position(|t| *t == w))
            .unwrap_or(0);
        self.scroll_to_selected();
        if let Some(theme) = self.selected()
            && Some(theme) != was
        {
            cx.emit(ThemePickerEvent::Preview(theme));
        }
        cx.notify();
    }

    /// Moves the selection by `by` (wrapping) and previews it.
    pub fn move_by(&mut self, by: isize, cx: &mut Context<Self>) {
        let total = self.listed().len();
        if total == 0 {
            return;
        }
        let at = self.selected.min(total - 1) as isize;
        self.selected = (at + by).rem_euclid(total as isize) as usize;
        self.scroll_to_selected();
        if let Some(theme) = self.selected() {
            cx.emit(ThemePickerEvent::Preview(theme));
        }
        cx.notify();
    }

    fn scroll_to_selected(&self) {
        if let Some(&ix) = self.child_ix.get(self.selected) {
            self.scroll.scroll_to_item(ix);
        }
    }

    /// Keeps the selected theme (nothing happens when none is listed).
    pub fn confirm(&mut self, cx: &mut Context<Self>) {
        if let Some(theme) = self.selected() {
            cx.emit(ThemePickerEvent::Confirm(theme));
        }
    }

    /// Goes back to the original theme.
    pub fn cancel(&mut self, cx: &mut Context<Self>) {
        cx.emit(ThemePickerEvent::Cancel(self.original));
    }

    fn header(label: &'static str, p: &Palette) -> gpui::AnyElement {
        div()
            .px(px(10.))
            .pt(px(8.))
            .pb(px(4.))
            .text_size(super::text::XXS)
            .line_height(super::text::XXS_LINE)
            .text_color(p.faint)
            .child(label)
            .into_any_element()
    }

    /// A strip of the theme's own colours: its background with its text,
    /// keyword, string and function colours on it.
    fn swatch(theme: &ThemeInfo) -> impl IntoElement {
        let t = Palette::named_or_default(theme.id);
        let dot = |c: Hsla| div().size(px(6.)).rounded_full().bg(c);
        div()
            .flex_none()
            .flex()
            .items_center()
            .gap(px(3.))
            .px(px(5.))
            .h(px(14.))
            .rounded(super::radius::SM)
            .border_1()
            .border_color(t.border_strong)
            .bg(t.background)
            .child(dot(t.body))
            .child(dot(t.syntax.keyword))
            .child(dot(t.syntax.string))
            .child(dot(t.syntax.function))
    }

    fn row(
        &self,
        ix: usize,
        theme: &'static ThemeInfo,
        selected: bool,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let current = theme == self.original;
        div()
            .id(SharedString::from(theme.id))
            .flex()
            .items_center()
            .gap(px(10.))
            .h(px(30.))
            .px(px(10.))
            .rounded(super::radius::MD)
            .text_size(super::text::SM)
            .text_color(if selected { p.body } else { p.soft })
            .when(selected, |d| d.bg(p.hover_strong))
            .when(!selected, |d| d.hover(|d| d.bg(p.hover)))
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| {
                this.selected = ix;
                this.confirm(cx);
            }))
            .child(Self::swatch(theme))
            .child(div().flex_1().min_w_0().truncate().child(theme.name))
            .when(current, |d| d.child(icon(IconName::Check, 14., p.quiet)))
            .into_any_element()
    }
}

impl Focusable for ThemePicker {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.input.focus_handle(cx)
    }
}

impl Render for ThemePicker {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = cx.palette().clone();
        let size = window.viewport_size();
        let (vw, vh) = (f32::from(size.width), f32::from(size.height));
        let listed = self.listed();
        let sel = self.selected.min(listed.len().saturating_sub(1));

        let mut children = Vec::new();
        let mut child_ix = Vec::with_capacity(listed.len());
        let mut last: Option<Appearance> = None;
        for (ix, theme) in listed.iter().enumerate() {
            if last != Some(theme.appearance) {
                last = Some(theme.appearance);
                children.push(Self::header(
                    match theme.appearance {
                        Appearance::Dark => "Dark themes",
                        Appearance::Light => "Light themes",
                    },
                    &p,
                ));
            }
            child_ix.push(children.len());
            children.push(self.row(ix, theme, ix == sel, &p, cx));
        }
        if listed.is_empty() {
            children.push(
                div()
                    .p(px(22.))
                    .text_center()
                    .text_size(super::text::SM)
                    .text_color(p.faint)
                    .child("No themes match.")
                    .into_any_element(),
            );
        }
        self.child_ix = child_ix;

        let header = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(10.))
            .h(px(46.))
            .px(px(14.))
            .border_b_1()
            .border_color(p.border)
            .child(icon(IconName::Palette, 14., p.faint))
            .child(
                div().flex_1().min_w_0().child(
                    Input::new(&self.input)
                        .appearance(false)
                        .px_0()
                        .py_0()
                        .h(px(28.))
                        .text_size(super::text::BASE),
                ),
            );
        let list = div()
            .id("theme-picker-list")
            .flex()
            .flex_col()
            .max_h(px((vh * 0.58).min(440.)))
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .p(px(4.))
            .children(children);
        let footer = div()
            .flex()
            .flex_none()
            .gap(px(16.))
            .border_t_1()
            .border_color(p.border)
            .px(px(14.))
            .py(px(8.))
            .font_family(super::MONO_FONT)
            .text_size(super::text::XXS)
            .text_color(p.faint)
            .child("↑↓ preview")
            .child("⏎ apply")
            .child(div().flex_1())
            .child("esc");
        let dialog = div()
            .id("theme-picker")
            .occlude()
            .w(px((vw - 32.).min(480.)))
            .flex()
            .flex_col()
            .overflow_hidden()
            .rounded(super::radius::XL)
            .border_1()
            .border_color(p.border)
            .bg(p.popover)
            .shadow_lg()
            .on_mouse_down(MouseButton::Left, |_, window, cx| {
                // Clicks inside keep the field focused.
                window.prevent_default();
                cx.stop_propagation();
            })
            .child(header)
            .child(list)
            .child(footer);
        // No dimming scrim: the window behind is the preview.
        div()
            .id("theme-picker-overlay")
            .key_context(KEY_CONTEXT)
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(|this, _: &SelectPrevious, _, cx| this.move_by(-1, cx)))
            .on_action(cx.listener(|this, _: &SelectNext, _, cx| this.move_by(1, cx)))
            .on_action(cx.listener(|this, _: &Confirm, _, cx| this.confirm(cx)))
            .on_action(cx.listener(|this, _: &Cancel, _, cx| this.cancel(cx)))
            .absolute()
            .inset_0()
            .occlude()
            .flex()
            .flex_col()
            .items_center()
            .pt(px(vh * 0.13))
            .font_family(super::UI_FONT)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    window.prevent_default();
                    this.cancel(cx);
                }),
            )
            .child(dialog)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_every_word_of_the_query() {
        assert_eq!(matches("").len(), THEMES.len());
        let names = |q: &str| matches(q).iter().map(|t| t.name).collect::<Vec<_>>();
        assert_eq!(names("solar LIGHT"), ["Solarized Light"]);
        assert_eq!(names("modern"), ["Dark Modern", "Light Modern"]);
        assert!(names("no such theme").is_empty());
    }

    #[gpui::test]
    fn arrows_preview_and_escape_goes_back(cx: &mut gpui::TestAppContext) {
        use std::cell::RefCell;
        use std::rc::Rc;

        cx.update(|cx| {
            gpui_component::init(cx);
            crate::theme::init(cx);
            bind_keys(cx);
        });
        let events = Rc::new(RefCell::new(Vec::new()));
        let (picker, vcx) = cx.add_window_view(ThemePicker::new);
        vcx.update(|_, cx| {
            let events = events.clone();
            cx.subscribe(&picker, move |_, e, _| events.borrow_mut().push(*e))
                .detach();
        });
        vcx.update(|window, cx| {
            let input = picker.read(cx).input().clone();
            window.focus(&input.focus_handle(cx), cx);
        });
        vcx.run_until_parked();

        vcx.simulate_keystrokes("down");
        vcx.simulate_keystrokes("down");
        vcx.simulate_keystrokes("up");
        vcx.simulate_keystrokes("escape");
        let ids: Vec<_> = events
            .borrow()
            .iter()
            .map(|e| match e {
                ThemePickerEvent::Preview(t) => format!("preview {}", t.id),
                ThemePickerEvent::Confirm(t) => format!("confirm {}", t.id),
                ThemePickerEvent::Cancel(t) => format!("cancel {}", t.id),
            })
            .collect();
        assert_eq!(
            ids,
            [
                format!("preview {}", THEMES[1].id),
                format!("preview {}", THEMES[2].id),
                format!("preview {}", THEMES[1].id),
                format!("cancel {}", THEMES[0].id),
            ]
        );

        events.borrow_mut().clear();
        vcx.update(|window, cx| picker.update(cx, |p, cx| p.set_query("github light", window, cx)));
        vcx.simulate_keystrokes("enter");
        assert_eq!(
            *events.borrow(),
            [
                ThemePickerEvent::Preview(crate::theme::find("github-light").expect("listed")),
                ThemePickerEvent::Confirm(crate::theme::find("github-light").expect("listed")),
            ]
        );
    }
}
