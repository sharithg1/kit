//! The shared themes: a [`Palette`] per built-in colour theme (the original
//! `main.css` `.dark` block of Boa's and Civet's Tauri apps, plus VS Code's
//! stock themes and a few popular ones), the type scale and the fonts.
//!
//! [`Palette`] is a global; read it with `cx.palette()` ([`ActivePalette`]).
//! [`init`] installs the default theme, [`set`] switches to another one by
//! id ([`THEMES`] lists them) at any time: it replaces the global, maps the
//! palette onto gpui-component's `Theme` so its widgets (inputs, tables,
//! menus, dialogs, scrollbars...) match, and refreshes every window. Views
//! that read colours in `render` follow along; anything that caches a colour
//! must observe the global. An app adds its own tokens (Boa: the SQL editor;
//! Civet: the terminal) in a palette of its own that derefs to this one, and
//! rebuilds it from this one after every [`set`].
//!
//! Every theme carries, besides the chrome, what VS Code themes carry for the
//! code and the terminal: [`Syntax`] (token colours), [`EditorColors`] (the
//! editor surface) and [`Ansi`] (the terminal's 16 colours), so an app's
//! highlighting and terminal can follow the theme too.
//!
//! **The rem is 13 px**, not Tailwind's 16: gpui-component's `Root` sets the
//! window's rem to `Theme::font_size` ([`text::SM`]). So GPUI's rem-based
//! helpers come out at 13/16 of the Tailwind class of the same name
//! (`gap_3()` is 9.75 px, `px_2()` 6.5 px, `text_sm()` 11.4 px, `h_8()` 26
//! px), and so do gpui-component's sizes (a medium `Input` or `Button` is
//! 26 px tall with 11.4 px text, an `xsmall` icon 9.75 px). When porting a
//! Tailwind class, write its value in px (`gap-3` → `.gap(px(12.))`) and
//! size text with [`text`].

mod builtin;
pub mod picker;

use std::sync::Arc;

use gpui::{App, Global, Hsla, Rgba, SharedString, rgb, rgba};
use gpui_component::{Theme, ThemeMode};

/// UI text. The Tauri apps' `--font-sans` starts with `-apple-system`, so its
/// chrome renders in the system font (SF Pro); Geist is only a fallback there.
pub const UI_FONT: &str = ".SystemUIFont";
/// Geist (bundled): the wordmark and anything that asks for Geist explicitly.
pub const GEIST: &str = "Geist";
/// Code, values and the SQL editor: Geist Mono (bundled).
pub const MONO_FONT: &str = "Geist Mono";

/// The type scale (`@theme` in main.css): size and line height in px.
pub mod text {
    use gpui::{Pixels, px};

    /// 11 / 16: meta (keycaps, counts, status bar).
    pub const XXS: Pixels = px(11.);
    pub const XXS_LINE: Pixels = px(16.);
    /// 12 / 18: secondary (sub-labels, descriptions, small buttons).
    pub const XS: Pixels = px(12.);
    pub const XS_LINE: Pixels = px(18.);
    /// 13 / 20: body (rows, tabs, menus, inputs, buttons, the editor).
    pub const SM: Pixels = px(13.);
    pub const SM_LINE: Pixels = px(20.);
    /// 14 / 20: group headers, dialog titles, the switcher input.
    pub const BASE: Pixels = px(14.);
    pub const BASE_LINE: Pixels = px(20.);
    /// 16 / 24: page headings.
    pub const LG: Pixels = px(16.);
    pub const LG_LINE: Pixels = px(24.);
    /// 20 / 28: settings page title.
    pub const XL: Pixels = px(20.);
    pub const XL_LINE: Pixels = px(28.);
}

/// Corner radii (`--radius: 0.5rem` and its steps).
pub mod radius {
    use gpui::{Pixels, px};

    pub const SM: Pixels = px(5.);
    pub const MD: Pixels = px(6.);
    pub const LG: Pixels = px(8.);
    pub const XL: Pixels = px(11.);
}

/// Whether a theme is dark or light (gpui-component's `ThemeMode`, and what
/// an app checks before drawing a white-on-dark detail of its own).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Appearance {
    Dark,
    Light,
}

impl Appearance {
    pub fn is_dark(self) -> bool {
        self == Appearance::Dark
    }
}

/// A built-in theme: its id (what an app saves in its prefs), the name the
/// picker shows, and whether it is dark.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ThemeInfo {
    pub id: &'static str,
    pub name: &'static str,
    pub appearance: Appearance,
}

/// The id of the theme apps start with: the original dark theme.
pub const DEFAULT_THEME: &str = "default-dark";

/// Every built-in theme, dark ones first, in the order the picker lists them.
pub const THEMES: &[ThemeInfo] = builtin::THEMES;

/// The built-in theme with this id.
pub fn find(id: &str) -> Option<&'static ThemeInfo> {
    THEMES.iter().find(|t| t.id == id)
}

/// Token colours for code (VS Code's `tokenColors`, by role). Every role has
/// a colour; a theme that doesn't tell two roles apart gives both the same.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Syntax {
    /// `editor.foreground`: code no rule colours.
    pub plain: Hsla,
    pub comment: Hsla,
    /// `keyword`, `storage`.
    pub keyword: Hsla,
    pub operator: Hsla,
    pub string: Hsla,
    /// `constant.numeric`.
    pub number: Hsla,
    /// `constant.language`, `support.constant`, escapes, booleans.
    pub constant: Hsla,
    /// `entity.name.type`, `support.type`, classes.
    pub type_: Hsla,
    /// `entity.name.function`, `support.function`.
    pub function: Hsla,
    /// `variable`, parameters.
    pub variable: Hsla,
    /// `variable.other.property`, object keys, fields, columns.
    pub property: Hsla,
    /// `entity.name.tag`, `markup.inserted`.
    pub tag: Hsla,
    /// `entity.other.attribute-name`.
    pub attribute: Hsla,
    /// `invalid`, `markup.deleted`.
    pub invalid: Hsla,
}

/// The code editor's surface (VS Code's `editor.*` and `editorLineNumber.*`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EditorColors {
    /// `editor.background`.
    pub background: Hsla,
    /// `editor.foreground`.
    pub foreground: Hsla,
    /// `editor.lineHighlightBackground`: the caret-line band.
    pub line: Hsla,
    /// `editorLineNumber.foreground`.
    pub gutter: Hsla,
    /// `editorLineNumber.activeForeground`: the caret line's number.
    pub gutter_active: Hsla,
    /// A divider inside the editor (`editorGroup.border`).
    pub divider: Hsla,
}

/// The terminal's colours (VS Code's `terminal.*`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ansi {
    /// `terminal.background`.
    pub background: Hsla,
    /// `terminal.foreground`.
    pub foreground: Hsla,
    /// `terminalCursor.foreground`.
    pub cursor: Hsla,
    /// `terminal.selectionBackground`.
    pub selection: Hsla,
    /// `terminal.ansi*`: black, red, green, yellow, blue, magenta, cyan,
    /// white, then the bright ones.
    pub colors: [Rgba; 16],
}

/// Every colour token of a theme. The chrome tokens keep their main.css
/// names (the default theme's values are main.css's `.dark` block); the
/// other themes map VS Code's workbench colours onto them.
#[derive(Debug, Clone, PartialEq)]
pub struct Palette {
    /// Which theme this is.
    pub theme: &'static ThemeInfo,

    // Surfaces
    /// `--background` #151616: the work area and the window
    /// (`editor.background`).
    pub background: Hsla,
    /// `--chrome` #181819: toolbars and the area around panels
    /// (`titleBar` / `statusBar` / `panel`).
    pub chrome: Hsla,
    /// `--sidebar` #181819 (`sideBar.background`).
    pub sidebar: Hsla,
    /// `--field` #212121: inputs, cards, selected pills
    /// (`input.background`).
    pub field: Hsla,
    /// `--card` #212121.
    pub card: Hsla,
    /// `--popover` #1f1f1f: menus and popovers (`menu.background`).
    pub popover: Hsla,
    /// `--muted` / `--accent` / `--secondary` #252626
    /// (`list.inactiveSelectionBackground`).
    pub muted: Hsla,
    /// `--input` #313131: input borders (`input.border`).
    pub input: Hsla,
    /// `--hover` rgb(255 255 255 / 0.035).
    pub hover: Hsla,
    /// `--hover-strong` rgb(255 255 255 / 0.07).
    pub hover_strong: Hsla,
    /// `--scrim` rgb(0 0 0 / 0.5): behind dialogs.
    pub scrim: Hsla,

    // Borders
    /// `--border` #262727: hairlines.
    pub border: Hsla,
    /// `--border-subtle` #212121.
    pub border_subtle: Hsla,
    /// `--border-strong` #3a3b3b.
    pub border_strong: Hsla,
    /// `--ring` #599de7: focus ring (`focusBorder`).
    pub ring: Hsla,

    // Text, brightest to dimmest
    /// `--body` / `--foreground` #f0f0f0.
    pub body: Hsla,
    /// `--soft` #b8b8b8.
    pub soft: Hsla,
    /// `--quiet` / `--muted-foreground` #999999.
    pub quiet: Hsla,
    /// `--faint` #8a8a8a.
    pub faint: Hsla,
    /// `--dim` #6b6b6b.
    pub dim: Hsla,
    /// `--ghost` #444546.
    pub ghost: Hsla,
    /// `--link` #7bafe9.
    pub link: Hsla,
    /// `::selection` rgb(89 157 231 / 0.35).
    pub selection: Hsla,

    // Status
    /// `--destructive` / `--status-err` #f07178.
    pub destructive: Hsla,
    /// `--status-err-text` #f49a9f.
    pub status_err_text: Hsla,
    /// `--status-run` #599de7.
    pub status_run: Hsla,
    /// `--status-wait` #f1b567.
    pub status_wait: Hsla,
    /// `--status-ok` #6fcf97.
    pub status_ok: Hsla,
    /// A fifth accent for what is done or merged (#a78bfa).
    pub status_done: Hsla,

    // Scrollbars
    pub scrollbar_thumb: Hsla,
    pub scrollbar_thumb_hover: Hsla,

    // Code and terminal
    pub syntax: Syntax,
    pub editor: EditorColors,
    pub ansi: Ansi,
}

impl Global for Palette {}

/// `#rrggbb` as a colour.
pub fn hex(value: u32) -> Hsla {
    rgb(value).into()
}

/// `#rrggbbaa` as a colour.
pub fn hexa(value: u32) -> Hsla {
    rgba(value).into()
}

/// `a` moved `t` (0–1) of the way to `b`, in sRGB, alpha included.
pub fn mix(a: Hsla, b: Hsla, t: f32) -> Hsla {
    let (a, b): (Rgba, Rgba) = (a.into(), b.into());
    let l = |x: f32, y: f32| x + (y - x) * t;
    Rgba {
        r: l(a.r, b.r),
        g: l(a.g, b.g),
        b: l(a.b, b.b),
        a: l(a.a, b.a),
    }
    .into()
}

impl Palette {
    /// The default theme: main.css's `.dark` block.
    pub fn dark() -> Self {
        builtin::default_dark()
    }

    /// The built-in theme with this id.
    pub fn named(id: &str) -> Option<Self> {
        builtin::palette(id)
    }

    /// The built-in theme with this id, or the default one for an unknown id
    /// (a theme saved by a newer version, or a typo in a prefs file).
    pub fn named_or_default(id: &str) -> Self {
        Self::named(id).unwrap_or_else(Self::dark)
    }

    pub fn appearance(&self) -> Appearance {
        self.theme.appearance
    }

    pub fn is_dark(&self) -> bool {
        self.theme.appearance.is_dark()
    }
}

/// Access to the palette from any context that derefs to [`App`].
pub trait ActivePalette {
    fn palette(&self) -> &Palette;
}

impl ActivePalette for App {
    fn palette(&self) -> &Palette {
        self.global::<Palette>()
    }
}

/// Installs the default theme. Call after `gpui_component::init`.
pub fn init(cx: &mut App) {
    install(Palette::dark(), cx);
}

/// Switches to the built-in theme `id` (the default one if `id` is unknown)
/// and returns the palette now installed. An app that adds tokens of its own
/// calls this, then rebuilds its palette from the returned one.
pub fn set(id: &str, cx: &mut App) -> Palette {
    let palette = Palette::named_or_default(id);
    install(palette.clone(), cx);
    palette
}

/// Installs `palette`: switches gpui-component to its mode (which reloads
/// gpui-component's own colours for that mode), maps the palette over them,
/// sets the [`Palette`] global and refreshes every window.
pub fn install(palette: Palette, cx: &mut App) {
    let mode = if palette.is_dark() {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };
    Theme::change(mode, None, cx);
    let p = palette.clone();
    Theme::update(cx, move |theme| apply(&p, theme));
    cx.set_global(palette);
}

/// Maps the palette onto gpui-component's theme colours, fonts and radii.
fn apply(p: &Palette, theme: &mut Theme) {
    theme.font_family = SharedString::new_static(UI_FONT);
    theme.font_size = text::SM;
    theme.mono_font_family = SharedString::new_static(MONO_FONT);
    theme.mono_font_size = text::SM;
    theme.radius = radius::MD;
    theme.radius_lg = radius::LG;
    theme.shadow = true;

    let c = &mut theme.colors;
    c.background = p.background;
    c.foreground = p.body;
    c.border = p.border;
    c.input = p.input;
    c.ring = p.ring;
    c.caret = p.body;
    c.selection = p.selection;
    c.link = p.link;
    c.link_hover = p.link;
    c.link_active = p.link;
    c.overlay = p.scrim;
    c.window_border = p.border;
    c.drag_border = p.ring;

    c.muted = p.muted;
    c.muted_foreground = p.quiet;
    c.accent = p.muted;
    c.accent_foreground = p.body;
    c.secondary = p.muted;
    c.secondary_foreground = p.body;
    c.secondary_hover = p.hover_strong;
    c.secondary_active = p.hover_strong;
    c.primary = p.body;
    c.primary_foreground = p.background;
    c.popover = p.popover;
    c.popover_foreground = p.body;
    c.group_box = p.card;
    c.group_box_foreground = p.body;

    c.danger = p.destructive;
    c.danger_foreground = p.body;
    c.success = p.status_ok;
    c.warning = p.status_wait;
    c.info = p.status_run;

    c.sidebar = p.sidebar;
    c.sidebar_foreground = p.soft;
    c.sidebar_border = p.border;
    c.sidebar_accent = p.muted;
    c.sidebar_accent_foreground = p.body;
    c.sidebar_primary = p.body;
    c.sidebar_primary_foreground = p.background;

    c.title_bar = p.background;
    c.title_bar_border = p.border;
    c.status_bar = p.chrome;
    c.status_bar_border = p.border;
    c.tab_bar = p.background;
    c.tab = p.background;
    c.tab_active = p.field;
    c.tab_foreground = p.quiet;
    c.tab_active_foreground = p.body;

    c.list = p.background;
    c.list_even = p.background;
    c.list_head = p.chrome;
    c.list_hover = p.hover;
    c.list_active = p.hover_strong;
    c.list_active_border = p.ring;

    c.table = p.background;
    c.table_even = p.background;
    c.table_head = p.chrome;
    c.table_head_foreground = p.quiet;
    c.table_hover = p.hover;
    c.table_active = p.selection;
    c.table_active_border = p.ring;
    c.table_row_border = p.border_subtle;

    c.scrollbar = gpui::transparent_black();
    c.scrollbar_thumb = p.scrollbar_thumb;
    c.scrollbar_thumb_hover = p.scrollbar_thumb_hover;

    // gpui-component's code editor reads its surface from the highlight
    // theme; the token colours stay the app's (it knows its grammars).
    let editor = &mut Arc::make_mut(&mut theme.highlight_theme).style;
    editor.editor_background = Some(p.editor.background);
    editor.editor_foreground = Some(p.editor.foreground);
    editor.editor_active_line = Some(p.editor.line);
    editor.editor_line_number = Some(p.editor.gutter);
    editor.editor_active_line_number = Some(p.editor.gutter_active);
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::px;

    #[test]
    fn dark_palette_matches_main_css() {
        let p = Palette::dark();
        assert_eq!(p.theme.id, DEFAULT_THEME);
        assert_eq!(p.background, hex(0x151616));
        assert_eq!(p.chrome, hex(0x181819));
        assert_eq!(p.field, hex(0x212121));
        assert_eq!(p.border, hex(0x262727));
        assert_eq!(p.body, hex(0xf0f0f0));
        assert_eq!(p.dim, hex(0x6b6b6b));
        assert_eq!(p.destructive, hex(0xf07178));
        // rgb(255 255 255 / 0.035) and 0.07
        assert!((p.hover.a - 0.035).abs() < 0.005, "{}", p.hover.a);
        assert!(
            (p.hover_strong.a - 0.07).abs() < 0.005,
            "{}",
            p.hover_strong.a
        );
        assert!((p.selection.a - 0.35).abs() < 0.005, "{}", p.selection.a);
    }

    #[test]
    fn type_scale() {
        let sizes = [text::XS, text::SM, text::BASE, text::LG, text::XL];
        assert_eq!(sizes, [px(12.), px(13.), px(14.), px(16.), px(20.)]);
    }

    #[test]
    fn every_theme_is_listed_once_and_builds() {
        let mut ids: Vec<_> = THEMES.iter().map(|t| t.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), THEMES.len(), "duplicate theme id");
        assert_eq!(THEMES[0].id, DEFAULT_THEME);
        for info in THEMES {
            let p = Palette::named(info.id).unwrap_or_else(|| panic!("{} builds", info.id));
            assert_eq!(p.theme, info);
            assert!(!info.name.is_empty());
        }
        assert!(THEMES.iter().any(|t| !t.appearance.is_dark()));
        assert_eq!(Palette::named_or_default("no-such-theme"), Palette::dark());
    }

    /// WCAG relative luminance.
    fn luminance(c: Hsla) -> f32 {
        let c: Rgba = c.into();
        let lin = |v: f32| {
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * lin(c.r) + 0.7152 * lin(c.g) + 0.0722 * lin(c.b)
    }

    fn contrast(a: Hsla, b: Hsla) -> f32 {
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn every_theme_keeps_text_readable() {
        for info in THEMES {
            let p = Palette::named(info.id).expect("builds");
            let id = info.id;
            assert_eq!(
                luminance(p.background) < 0.2,
                p.is_dark(),
                "{id}: background matches its appearance"
            );
            for (name, bg) in [
                ("background", p.background),
                ("sidebar", p.sidebar),
                ("popover", p.popover),
            ] {
                let c = contrast(p.body, bg);
                assert!(c >= 7., "{id}: body on {name} {c}");
                let c = contrast(p.quiet, bg);
                assert!(c >= 3., "{id}: quiet on {name} {c}");
            }
            let c = contrast(p.syntax.plain, p.editor.background);
            assert!(c >= 4.5, "{id}: code on the editor {c}");
            let c = contrast(p.ansi.foreground, p.ansi.background);
            assert!(c >= 4.5, "{id}: terminal text {c}");
        }
    }

    #[test]
    fn mix_is_linear_in_srgb() {
        let m: Rgba = mix(hex(0x000000), hex(0xffffff), 0.5).into();
        assert!((m.r - 0.5).abs() < 0.001 && (m.a - 1.).abs() < 0.001);
        assert_eq!(mix(hex(0x123456), hex(0xabcdef), 0.), hex(0x123456));
    }

    #[gpui::test]
    fn set_switches_the_palette_and_gpui_components_mode(cx: &mut gpui::TestAppContext) {
        use gpui_component::ActiveTheme as _;
        cx.update(|cx| {
            gpui_component::init(cx);
            init(cx);
            assert!(cx.theme().is_dark());
            assert_eq!(cx.theme().background, hex(0x151616));

            let p = set("light-modern", cx);
            assert_eq!(cx.palette(), &p);
            assert!(!cx.theme().is_dark());
            assert_eq!(cx.theme().background, p.background);
            assert_eq!(cx.theme().foreground, p.body);
            assert_eq!(
                cx.theme().highlight_theme.style.editor_background,
                Some(p.editor.background)
            );

            // An unknown id falls back to the default theme.
            set("nope", cx);
            assert_eq!(cx.palette().theme.id, DEFAULT_THEME);
            assert!(cx.theme().is_dark());
        });
    }
}
