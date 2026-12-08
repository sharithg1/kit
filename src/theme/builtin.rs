//! The built-in themes' colours.
//!
//! The default theme is main.css's `.dark` block, exactly. The others take
//! their values from the VS Code themes of the same name (VS Code's own
//! themes, MIT; Solarized, MIT; One Dark Pro, MIT; Dracula, MIT; Nord, MIT;
//! GitHub's primer themes, MIT): the workbench colours fill the chrome
//! tokens, `tokenColors` fill [`Syntax`], `terminal.ansi*` fill [`Ansi`].
//! Text steps between `body` and the background (`soft` … `ghost`) and the
//! translucent hovers are derived the same way for every theme, so a token
//! means the same thing in each.

use gpui::{Rgba, rgb};

use super::{Ansi, Appearance, EditorColors, Palette, Syntax, ThemeInfo, hex, hexa, mix};

const fn info(id: &'static str, name: &'static str, appearance: Appearance) -> ThemeInfo {
    ThemeInfo {
        id,
        name,
        appearance,
    }
}

use Appearance::{Dark, Light};

pub(super) const THEMES: &[ThemeInfo] = &[
    info("default-dark", "Default Dark", Dark),
    info("dark-modern", "Dark Modern", Dark),
    info("dark-plus", "Dark+", Dark),
    info("monokai", "Monokai", Dark),
    info("one-dark", "One Dark", Dark),
    info("dracula", "Dracula", Dark),
    info("nord", "Nord", Dark),
    info("solarized-dark", "Solarized Dark", Dark),
    info("github-dark", "GitHub Dark", Dark),
    info("default-light", "Default Light", Light),
    info("light-modern", "Light Modern", Light),
    info("light-plus", "Light+", Light),
    info("solarized-light", "Solarized Light", Light),
    info("github-light", "GitHub Light", Light),
];

fn theme(id: &str) -> &'static ThemeInfo {
    super::find(id).expect("listed in THEMES")
}

pub(super) fn palette(id: &str) -> Option<Palette> {
    Some(match super::find(id)?.id {
        "default-dark" => default_dark(),
        "dark-modern" => dark_modern(),
        "dark-plus" => dark_plus(),
        "monokai" => monokai(),
        "one-dark" => one_dark(),
        "dracula" => dracula(),
        "nord" => nord(),
        "solarized-dark" => solarized_dark(),
        "github-dark" => github_dark(),
        "default-light" => default_light(),
        "light-modern" => light_modern(),
        "light-plus" => light_plus(),
        "solarized-light" => solarized_light(),
        "github-light" => github_light(),
        _ => return None,
    })
}

/// 16 `#rrggbb` values as the terminal's ANSI colours.
fn ansi16(c: [u32; 16]) -> [Rgba; 16] {
    c.map(rgb)
}

/// What a theme gives; [`Chrome::build`] derives the rest.
struct Chrome {
    id: &'static str,
    background: u32,
    chrome: u32,
    sidebar: u32,
    field: u32,
    popover: u32,
    muted: u32,
    input: u32,
    border: u32,
    border_strong: u32,
    ring: u32,
    body: u32,
    link: u32,
    /// `#rrggbbaa`.
    selection: u32,
    destructive: u32,
    wait: u32,
    ok: u32,
    run: u32,
    done: u32,
}

impl Chrome {
    fn build(self, syntax: Syntax, editor: EditorColors, ansi: Ansi) -> Palette {
        let theme = theme(self.id);
        let dark = theme.appearance.is_dark();
        let (background, body) = (hex(self.background), hex(self.body));
        // How far from the background towards `body` each text step sits:
        // main.css's greys over #151616 on dark; a little further on light
        // backgrounds, where the same steps read fainter.
        let steps: [f32; 5] = if dark {
            [0.744, 0.603, 0.534, 0.393, 0.215]
        } else {
            [0.82, 0.68, 0.6, 0.46, 0.25]
        };
        let text = |i: usize| mix(background, body, steps[i]);
        // White veils on dark themes, black ones on light.
        let (veil, hovers, scrim, thumbs) = if dark {
            (hex(0xffffff), (0.035, 0.07), 0.5, (0.1, 0.2))
        } else {
            (hex(0x000000), (0.04, 0.07), 0.3, (0.18, 0.3))
        };
        let destructive = hex(self.destructive);
        let field = hex(self.field);
        let border = hex(self.border);
        Palette {
            theme,
            background,
            chrome: hex(self.chrome),
            sidebar: hex(self.sidebar),
            field,
            card: field,
            popover: hex(self.popover),
            muted: hex(self.muted),
            input: hex(self.input),
            hover: veil.opacity(hovers.0),
            hover_strong: veil.opacity(hovers.1),
            scrim: hex(0x000000).opacity(scrim),
            border,
            border_subtle: mix(border, background, 0.4),
            border_strong: hex(self.border_strong),
            ring: hex(self.ring),
            body,
            soft: text(0),
            quiet: text(1),
            faint: text(2),
            dim: text(3),
            ghost: text(4),
            link: hex(self.link),
            selection: hexa(self.selection),
            destructive,
            // Error text a step towards the text colour, so it reads as text.
            status_err_text: mix(destructive, body, if dark { 0.3 } else { 0.2 }),
            status_run: hex(self.run),
            status_wait: hex(self.wait),
            status_ok: hex(self.ok),
            status_done: hex(self.done),
            scrollbar_thumb: veil.opacity(thumbs.0),
            scrollbar_thumb_hover: veil.opacity(thumbs.1),
            syntax,
            editor,
            ansi,
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn syntax(
    plain: u32,
    comment: u32,
    keyword: u32,
    operator: u32,
    string: u32,
    number: u32,
    constant: u32,
    type_: u32,
    function: u32,
    variable: u32,
    property: u32,
    tag: u32,
    attribute: u32,
    invalid: u32,
) -> Syntax {
    Syntax {
        plain: hex(plain),
        comment: hex(comment),
        keyword: hex(keyword),
        operator: hex(operator),
        string: hex(string),
        number: hex(number),
        constant: hex(constant),
        type_: hex(type_),
        function: hex(function),
        variable: hex(variable),
        property: hex(property),
        tag: hex(tag),
        attribute: hex(attribute),
        invalid: hex(invalid),
    }
}

/// `line` is `#rrggbbaa`: many themes draw the caret line translucent.
fn editor(
    background: u32,
    foreground: u32,
    line: u32,
    gutter: u32,
    active: u32,
    divider: u32,
) -> EditorColors {
    EditorColors {
        background: hex(background),
        foreground: hex(foreground),
        line: hexa(line),
        gutter: hex(gutter),
        gutter_active: hex(active),
        divider: hex(divider),
    }
}

/// `selection` is `#rrggbbaa`.
fn ansi(background: u32, foreground: u32, cursor: u32, selection: u32, colors: [u32; 16]) -> Ansi {
    Ansi {
        background: hex(background),
        foreground: hex(foreground),
        cursor: hex(cursor),
        selection: hexa(selection),
        colors: ansi16(colors),
    }
}

/// GitHub's `github-dark-default` tokens (what Civet's Tauri app highlighted
/// code with, through Shiki).
fn github_dark_syntax() -> Syntax {
    syntax(
        0xe6edf3, 0x8b949e, 0xff7b72, 0xff7b72, 0xa5d6ff, 0x79c0ff, 0x79c0ff, 0xffa657, 0xd2a8ff,
        0xffa657, 0x79c0ff, 0x7ee787, 0x79c0ff, 0xffa198,
    )
}

/// GitHub's `github-light-default` tokens.
fn github_light_syntax() -> Syntax {
    syntax(
        0x1f2328, 0x6e7781, 0xcf222e, 0xcf222e, 0x0a3069, 0x0550ae, 0x0550ae, 0x953800, 0x8250df,
        0x953800, 0x0550ae, 0x116329, 0x0550ae, 0x82071e,
    )
}

/// VS Code's Dark+ tokens (Dark Modern inherits them), with its editor text.
fn dark_plus_syntax(plain: u32) -> Syntax {
    syntax(
        plain, 0x6a9955, 0x569cd6, 0xd4d4d4, 0xce9178, 0xb5cea8, 0x4fc1ff, 0x4ec9b0, 0xdcdcaa,
        0x9cdcfe, 0x9cdcfe, 0x569cd6, 0x9cdcfe, 0xf44747,
    )
}

/// VS Code's Light+ tokens (Light Modern inherits them), with its editor
/// text.
fn light_plus_syntax(plain: u32) -> Syntax {
    syntax(
        plain, 0x008000, 0x0000ff, plain, 0xa31515, 0x098658, 0x0070c1, 0x267f99, 0x795e26,
        0x001080, 0x001080, 0x800000, 0xe50000, 0xcd3131,
    )
}

/// VS Code's default terminal colours for dark themes.
const VSCODE_DARK_ANSI: [u32; 16] = [
    0x000000, 0xcd3131, 0x0dbc79, 0xe5e510, 0x2472c8, 0xbc3fbc, 0x11a8cd, 0xe5e5e5, 0x666666,
    0xf14c4c, 0x23d18b, 0xf5f543, 0x3b8eea, 0xd670d6, 0x29b8db, 0xe5e5e5,
];

/// VS Code's default terminal colours for light themes.
const VSCODE_LIGHT_ANSI: [u32; 16] = [
    0x000000, 0xcd3131, 0x107c10, 0x949800, 0x0451a5, 0xbc05bc, 0x0598bc, 0x555555, 0x666666,
    0xcd3131, 0x14ce14, 0xb5ba00, 0x0451a5, 0xbc05bc, 0x0598bc, 0xa5a5a5,
];

/// main.css `.dark`, Civet's terminal (terminal-options.ts: Ghostty's
/// default palette with softer text) and Boa's SQL editor surface.
pub(super) fn default_dark() -> Palette {
    let p = Chrome {
        id: "default-dark",
        background: 0x151616,
        chrome: 0x181819,
        sidebar: 0x181819,
        field: 0x212121,
        popover: 0x1f1f1f,
        muted: 0x252626,
        input: 0x313131,
        border: 0x262727,
        border_strong: 0x3a3b3b,
        ring: 0x599de7,
        body: 0xf0f0f0,
        link: 0x7bafe9,
        selection: 0x599de759,
        destructive: 0xf07178,
        wait: 0xf1b567,
        ok: 0x6fcf97,
        run: 0x599de7,
        done: 0xa78bfa,
    }
    .build(
        github_dark_syntax(),
        editor(0x1e1f22, 0xf0f0f0, 0x26282eff, 0x4b5059, 0xa1a3ab, 0x313438),
        ansi(
            0x282c34,
            0xe0e0e0,
            0xffffff,
            0xffffffff,
            [
                0x1d1f21, 0xcc6666, 0xb5bd68, 0xf0c674, 0x81a2be, 0xb294bb, 0x8abeb7, 0xc5c8c6,
                0x666666, 0xd54e53, 0xb9ca4a, 0xe7c547, 0x7aa6da, 0xc397d8, 0x70c0b1, 0xeaeaea,
            ],
        ),
    );
    // main.css's own values where they don't follow the derived steps.
    Palette {
        card: hex(0x212121),
        hover: hexa(0xffffff09),
        hover_strong: hexa(0xffffff12),
        scrim: hexa(0x00000080),
        border_subtle: hex(0x212121),
        soft: hex(0xb8b8b8),
        quiet: hex(0x999999),
        faint: hex(0x8a8a8a),
        dim: hex(0x6b6b6b),
        ghost: hex(0x444546),
        status_err_text: hex(0xf49a9f),
        scrollbar_thumb: hexa(0xffffff1a),
        scrollbar_thumb_hover: hexa(0xffffff33),
        ..p
    }
}

/// The default theme's light counterpart: the same neutral greys and
/// accents, darkened to read on white.
fn default_light() -> Palette {
    Chrome {
        id: "default-light",
        background: 0xffffff,
        chrome: 0xf7f7f7,
        sidebar: 0xf7f7f7,
        field: 0xefefef,
        popover: 0xffffff,
        muted: 0xebebeb,
        input: 0xd6d6d6,
        border: 0xe4e4e4,
        border_strong: 0xcfcfcf,
        ring: 0x2f7fd6,
        body: 0x18181b,
        link: 0x1f6fca,
        selection: 0x2f7fd640,
        destructive: 0xd73a49,
        wait: 0xb26b00,
        ok: 0x1a8f4c,
        run: 0x2f7fd6,
        done: 0x7c4fd8,
    }
    .build(
        github_light_syntax(),
        editor(0xffffff, 0x18181b, 0xf4f4f5ff, 0xa1a1aa, 0x3f3f46, 0xe4e4e4),
        ansi(0xffffff, 0x1f2328, 0x1f2328, 0x2f7fd640, GITHUB_LIGHT_ANSI),
    )
}

fn dark_modern() -> Palette {
    Chrome {
        id: "dark-modern",
        background: 0x1f1f1f,
        chrome: 0x181818,
        sidebar: 0x181818,
        field: 0x313131,
        popover: 0x1f1f1f,
        muted: 0x2a2d2e,
        input: 0x3c3c3c,
        border: 0x2b2b2b,
        border_strong: 0x454545,
        ring: 0x0078d4,
        body: 0xcccccc,
        link: 0x4daafc,
        selection: 0x264f78ff,
        destructive: 0xf85149,
        wait: 0xcca700,
        ok: 0x89d185,
        run: 0x3794ff,
        done: 0xb180d7,
    }
    .build(
        dark_plus_syntax(0xcccccc),
        editor(0x1f1f1f, 0xcccccc, 0x282828ff, 0x6e7681, 0xcccccc, 0x2b2b2b),
        ansi(0x181818, 0xcccccc, 0xaeafad, 0x264f78ff, VSCODE_DARK_ANSI),
    )
}

fn dark_plus() -> Palette {
    Chrome {
        id: "dark-plus",
        background: 0x1e1e1e,
        chrome: 0x252526,
        sidebar: 0x252526,
        field: 0x3c3c3c,
        popover: 0x252526,
        muted: 0x37373d,
        input: 0x3c3c3c,
        border: 0x333333,
        border_strong: 0x454545,
        ring: 0x007fd4,
        body: 0xcccccc,
        link: 0x3794ff,
        selection: 0x264f78ff,
        destructive: 0xf48771,
        wait: 0xcca700,
        ok: 0x89d185,
        run: 0x007acc,
        done: 0xb180d7,
    }
    .build(
        dark_plus_syntax(0xd4d4d4),
        editor(0x1e1e1e, 0xd4d4d4, 0x282828ff, 0x858585, 0xc6c6c6, 0x444444),
        ansi(0x1e1e1e, 0xcccccc, 0xaeafad, 0x264f78ff, VSCODE_DARK_ANSI),
    )
}

fn monokai() -> Palette {
    Chrome {
        id: "monokai",
        background: 0x272822,
        chrome: 0x1e1f1c,
        sidebar: 0x1e1f1c,
        field: 0x414339,
        popover: 0x1e1f1c,
        muted: 0x3e3d32,
        input: 0x414339,
        border: 0x3e3d32,
        border_strong: 0x75715e,
        ring: 0x99947c,
        body: 0xf8f8f2,
        link: 0x66d9ef,
        selection: 0x878b9166,
        destructive: 0xf92672,
        wait: 0xe6db74,
        ok: 0xa6e22e,
        run: 0x66d9ef,
        done: 0xae81ff,
    }
    .build(
        syntax(
            0xf8f8f2, 0x88846f, 0xf92672, 0xf92672, 0xe6db74, 0xae81ff, 0xae81ff, 0x66d9ef,
            0xa6e22e, 0xfd971f, 0xf8f8f2, 0xf92672, 0xa6e22e, 0xf44747,
        ),
        editor(0x272822, 0xf8f8f2, 0x3e3d32ff, 0x90908a, 0xc2c2bf, 0x34352f),
        ansi(
            0x272822,
            0xf8f8f2,
            0xf8f8f0,
            0x878b9180,
            [
                0x333333, 0xc4265e, 0x86b42b, 0xb3b42b, 0x6a7ec8, 0x8c6bc8, 0x56adbc, 0xe3e3dd,
                0x666666, 0xf92672, 0xa6e22e, 0xe2e22e, 0x819aff, 0xae81ff, 0x66d9ef, 0xf8f8f2,
            ],
        ),
    )
}

fn one_dark() -> Palette {
    Chrome {
        id: "one-dark",
        background: 0x282c34,
        chrome: 0x21252b,
        sidebar: 0x21252b,
        field: 0x2c313a,
        popover: 0x21252b,
        muted: 0x2c313a,
        input: 0x3e4452,
        border: 0x181a1f,
        border_strong: 0x3e4452,
        ring: 0x528bff,
        body: 0xd7dae0,
        link: 0x61afef,
        selection: 0x3e4451ff,
        destructive: 0xe06c75,
        wait: 0xe5c07b,
        ok: 0x98c379,
        run: 0x61afef,
        done: 0xc678dd,
    }
    .build(
        syntax(
            0xabb2bf, 0x7f848e, 0xc678dd, 0x56b6c2, 0x98c379, 0xd19a66, 0xd19a66, 0xe5c07b,
            0x61afef, 0xe06c75, 0xe06c75, 0xe06c75, 0xd19a66, 0xf44747,
        ),
        editor(0x282c34, 0xabb2bf, 0x2c313cff, 0x495162, 0xabb2bf, 0x181a1f),
        ansi(
            0x282c34,
            0xabb2bf,
            0x528bff,
            0x3e4451ff,
            [
                0x3f4451, 0xe05561, 0x8cc265, 0xd18f52, 0x4aa5f0, 0xc162de, 0x42b3c2, 0xd7dae0,
                0x4f5666, 0xff616e, 0xa5e075, 0xf0a45d, 0x4dc4ff, 0xde73ff, 0x4cd1e0, 0xe6e6e6,
            ],
        ),
    )
}

fn dracula() -> Palette {
    Chrome {
        id: "dracula",
        background: 0x282a36,
        chrome: 0x21222c,
        sidebar: 0x21222c,
        field: 0x343746,
        popover: 0x21222c,
        muted: 0x44475a,
        input: 0x44475a,
        border: 0x191a21,
        border_strong: 0x6272a4,
        ring: 0xbd93f9,
        body: 0xf8f8f2,
        link: 0x8be9fd,
        selection: 0x44475aff,
        destructive: 0xff5555,
        wait: 0xffb86c,
        ok: 0x50fa7b,
        run: 0x8be9fd,
        done: 0xbd93f9,
    }
    .build(
        syntax(
            0xf8f8f2, 0x6272a4, 0xff79c6, 0xff79c6, 0xf1fa8c, 0xbd93f9, 0xbd93f9, 0x8be9fd,
            0x50fa7b, 0xffb86c, 0xf8f8f2, 0xff79c6, 0x50fa7b, 0xff5555,
        ),
        editor(0x282a36, 0xf8f8f2, 0x44475a75, 0x6272a4, 0xf8f8f2, 0x191a21),
        ansi(
            0x282a36,
            0xf8f8f2,
            0xf8f8f2,
            0x44475aff,
            [
                0x21222c, 0xff5555, 0x50fa7b, 0xf1fa8c, 0xbd93f9, 0xff79c6, 0x8be9fd, 0xf8f8f2,
                0x6272a4, 0xff6e6e, 0x69ff94, 0xffffa5, 0xd6acff, 0xff92df, 0xa4ffff, 0xffffff,
            ],
        ),
    )
}

fn nord() -> Palette {
    Chrome {
        id: "nord",
        background: 0x2e3440,
        chrome: 0x3b4252,
        sidebar: 0x2e3440,
        field: 0x3b4252,
        popover: 0x3b4252,
        muted: 0x434c5e,
        input: 0x4c566a,
        border: 0x3b4252,
        border_strong: 0x4c566a,
        ring: 0x88c0d0,
        body: 0xeceff4,
        link: 0x88c0d0,
        selection: 0x434c5ecc,
        destructive: 0xbf616a,
        wait: 0xebcb8b,
        ok: 0xa3be8c,
        run: 0x81a1c1,
        done: 0xb48ead,
    }
    .build(
        syntax(
            0xd8dee9, 0x616e88, 0x81a1c1, 0x81a1c1, 0xa3be8c, 0xb48ead, 0x81a1c1, 0x8fbcbb,
            0x88c0d0, 0xd8dee9, 0xd8dee9, 0x81a1c1, 0x8fbcbb, 0xbf616a,
        ),
        editor(0x2e3440, 0xd8dee9, 0x3b4252ff, 0x4c566a, 0xd8dee9, 0x3b4252),
        ansi(
            0x2e3440,
            0xd8dee9,
            0xd8dee9,
            0x434c5ecc,
            [
                0x3b4252, 0xbf616a, 0xa3be8c, 0xebcb8b, 0x81a1c1, 0xb48ead, 0x88c0d0, 0xe5e9f0,
                0x4c566a, 0xbf616a, 0xa3be8c, 0xebcb8b, 0x81a1c1, 0xb48ead, 0x8fbcbb, 0xeceff4,
            ],
        ),
    )
}

/// Solarized's accents (both variants share them) as token colours.
fn solarized_syntax(plain: u32, emphasis: u32) -> Syntax {
    syntax(
        plain, 0x586e75, 0x859900, 0x859900, 0x2aa198, 0xd33682, 0xcb4b16, 0xb58900, 0x268bd2,
        0x268bd2, emphasis, 0x268bd2, emphasis, 0xdc322f,
    )
}

const SOLARIZED_ANSI: [u32; 16] = [
    0x073642, 0xdc322f, 0x859900, 0xb58900, 0x268bd2, 0xd33682, 0x2aa198, 0xeee8d5, 0x002b36,
    0xcb4b16, 0x586e75, 0x657b83, 0x839496, 0x6c71c4, 0x93a1a1, 0xfdf6e3,
];

fn solarized_dark() -> Palette {
    Chrome {
        id: "solarized-dark",
        background: 0x002b36,
        chrome: 0x00212b,
        sidebar: 0x00212b,
        field: 0x003847,
        popover: 0x00212b,
        muted: 0x073642,
        input: 0x0f4b5a,
        border: 0x073642,
        border_strong: 0x586e75,
        ring: 0x2aa198,
        body: 0xeee8d5,
        link: 0x268bd2,
        selection: 0x274642ff,
        destructive: 0xdc322f,
        wait: 0xb58900,
        ok: 0x859900,
        run: 0x268bd2,
        done: 0x6c71c4,
    }
    .build(
        solarized_syntax(0x839496, 0x93a1a1),
        editor(0x002b36, 0x839496, 0x073642ff, 0x586e75, 0x93a1a1, 0x00212b),
        ansi(0x002b36, 0x839496, 0x93a1a1, 0x274642ff, SOLARIZED_ANSI),
    )
}

fn solarized_light() -> Palette {
    Chrome {
        id: "solarized-light",
        background: 0xfdf6e3,
        chrome: 0xeee8d5,
        sidebar: 0xeee8d5,
        field: 0xe6dfca,
        popover: 0xfdf6e3,
        muted: 0xe6dfca,
        input: 0xd3cbb7,
        border: 0xddd6c1,
        border_strong: 0xc9c1ab,
        ring: 0xb49471,
        body: 0x073642,
        link: 0x268bd2,
        selection: 0x268bd233,
        destructive: 0xdc322f,
        wait: 0xb58900,
        ok: 0x859900,
        run: 0x268bd2,
        done: 0x6c71c4,
    }
    .build(
        solarized_syntax(0x586e75, 0x073642),
        editor(0xfdf6e3, 0x586e75, 0xeee8d5ff, 0x93a1a1, 0x586e75, 0xddd6c1),
        ansi(0xfdf6e3, 0x586e75, 0x586e75, 0xeee8d5ff, SOLARIZED_ANSI),
    )
}

fn github_dark() -> Palette {
    Chrome {
        id: "github-dark",
        background: 0x0d1117,
        chrome: 0x010409,
        sidebar: 0x010409,
        field: 0x161b22,
        popover: 0x161b22,
        muted: 0x21262d,
        input: 0x30363d,
        border: 0x30363d,
        border_strong: 0x484f58,
        ring: 0x1f6feb,
        body: 0xe6edf3,
        link: 0x4493f8,
        selection: 0x388bfd40,
        destructive: 0xf85149,
        wait: 0xd29922,
        ok: 0x3fb950,
        run: 0x4493f8,
        done: 0xa371f7,
    }
    .build(
        github_dark_syntax(),
        editor(0x0d1117, 0xe6edf3, 0x6e76811a, 0x6e7681, 0xe6edf3, 0x30363d),
        ansi(
            0x0d1117,
            0xe6edf3,
            0x4493f8,
            0x264f78ff,
            [
                0x484f58, 0xff7b72, 0x3fb950, 0xd29922, 0x58a6ff, 0xbc8cff, 0x39c5cf, 0xb1bac4,
                0x6e7681, 0xffa198, 0x56d364, 0xe3b341, 0x79c0ff, 0xd2a8ff, 0x56d4dd, 0xffffff,
            ],
        ),
    )
}

const GITHUB_LIGHT_ANSI: [u32; 16] = [
    0x24292f, 0xcf222e, 0x116329, 0x4d2d00, 0x0969da, 0x8250df, 0x1b7c83, 0x6e7781, 0x57606a,
    0xa40e26, 0x1a7f37, 0x633c01, 0x218bff, 0xa475f9, 0x3192aa, 0x8c959f,
];

fn github_light() -> Palette {
    Chrome {
        id: "github-light",
        background: 0xffffff,
        chrome: 0xf6f8fa,
        sidebar: 0xf6f8fa,
        field: 0xeff2f5,
        popover: 0xffffff,
        muted: 0xeaeef2,
        input: 0xd0d7de,
        border: 0xd0d7de,
        border_strong: 0xafb8c1,
        ring: 0x0969da,
        body: 0x1f2328,
        link: 0x0969da,
        selection: 0x0969da33,
        destructive: 0xd1242f,
        wait: 0x9a6700,
        ok: 0x1a7f37,
        run: 0x0969da,
        done: 0x8250df,
    }
    .build(
        github_light_syntax(),
        editor(0xffffff, 0x1f2328, 0xeaeef280, 0x8c959f, 0x1f2328, 0xd0d7de),
        ansi(0xffffff, 0x1f2328, 0x0969da, 0x0969da33, GITHUB_LIGHT_ANSI),
    )
}

fn light_modern() -> Palette {
    Chrome {
        id: "light-modern",
        background: 0xffffff,
        chrome: 0xf8f8f8,
        sidebar: 0xf8f8f8,
        field: 0xf0f0f0,
        popover: 0xffffff,
        muted: 0xe8e8e8,
        input: 0xcecece,
        border: 0xe5e5e5,
        border_strong: 0xcecece,
        ring: 0x005fb8,
        body: 0x1f1f1f,
        link: 0x005fb8,
        selection: 0xadd6ffff,
        destructive: 0xd32f2f,
        wait: 0xbf8803,
        ok: 0x388a34,
        run: 0x005fb8,
        done: 0x652d90,
    }
    .build(
        light_plus_syntax(0x3b3b3b),
        editor(0xffffff, 0x3b3b3b, 0xf5f5f5ff, 0x6e7681, 0x171184, 0xe5e5e5),
        ansi(0xf8f8f8, 0x3b3b3b, 0x3b3b3b, 0xadd6ffff, VSCODE_LIGHT_ANSI),
    )
}

fn light_plus() -> Palette {
    Chrome {
        id: "light-plus",
        background: 0xffffff,
        chrome: 0xf3f3f3,
        sidebar: 0xf3f3f3,
        field: 0xe8e8e8,
        popover: 0xffffff,
        muted: 0xe4e6f1,
        input: 0xcecece,
        border: 0xe7e7e7,
        border_strong: 0xcecece,
        ring: 0x0090f1,
        body: 0x333333,
        link: 0x006ab1,
        selection: 0xadd6ffff,
        destructive: 0xa1260d,
        wait: 0xbf8803,
        ok: 0x388a34,
        run: 0x007acc,
        done: 0x652d90,
    }
    .build(
        light_plus_syntax(0x000000),
        editor(0xffffff, 0x000000, 0xf5f5f5ff, 0x237893, 0x0b216f, 0xe7e7e7),
        ansi(0xffffff, 0x333333, 0x333333, 0xadd6ffff, VSCODE_LIGHT_ANSI),
    )
}
