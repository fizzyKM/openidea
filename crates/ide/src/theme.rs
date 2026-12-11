//! Design tokens for the native workbench.
//!
//! Values mirror `src/styles/tokens.css` (Islands Light and Islands Dark). The
//! GPUI frontend uses the same names as the CSS variables so a component can be
//! ported without translating colour roles. Never put a literal colour in a
//! component: add it here, in both themes.

use gpui::{Rgba, rgb};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeMode {
    Light,
    Dark,
}

impl ThemeMode {
    pub fn toggled(self) -> Self {
        match self {
            Self::Light => Self::Dark,
            Self::Dark => Self::Light,
        }
    }
}

#[derive(Clone, Copy, Debug)]
// The token set mirrors `src/styles/tokens.css` in full; a ported component may
// not read every role yet, and the design system stays complete as it grows.
#[allow(dead_code)]
pub struct Theme {
    pub mode: ThemeMode,
    pub frame: Rgba,
    pub island: Rgba,
    pub elevated: Rgba,
    pub popup: Rgba,
    pub ink: Rgba,
    pub ink_strong: Rgba,
    pub ink_secondary: Rgba,
    pub ink_muted: Rgba,
    pub ink_faint: Rgba,
    pub border: Rgba,
    pub border_button: Rgba,
    pub selection: Rgba,
    pub selection_inactive: Rgba,
    pub hover: Rgba,
    pub accent: Rgba,
    pub accent_text: Rgba,
    pub danger: Rgba,
    pub warning: Rgba,
    pub success: Rgba,
    pub info: Rgba,
    pub vcs_modified: Rgba,
    pub vcs_added: Rgba,
    pub vcs_deleted: Rgba,
    pub vcs_untracked: Rgba,
    pub syn_keyword: Rgba,
    pub syn_string: Rgba,
    pub syn_comment: Rgba,
    pub syn_function: Rgba,
}

impl Theme {
    pub fn light() -> Self {
        Self {
            mode: ThemeMode::Light,
            frame: rgb(0xe9eaee),
            island: rgb(0xffffff),
            elevated: rgb(0xf7f8f9),
            popup: rgb(0xffffff),
            ink: rgb(0x000000),
            ink_strong: rgb(0x000000),
            ink_secondary: rgb(0x5f6269),
            ink_muted: rgb(0x6c707e),
            ink_faint: rgb(0x9fa2a8),
            border: rgb(0xe9eaee),
            border_button: rgb(0xd1d3d9),
            selection: rgb(0xd0dffe),
            selection_inactive: rgb(0xe4e6eb),
            hover: rgb(0x00000014),
            accent: rgb(0x3871e1),
            accent_text: rgb(0xffffff),
            danger: rgb(0xc54e58),
            warning: rgb(0xa56906),
            success: rgb(0x338555),
            info: rgb(0x2f5eb9),
            vcs_modified: rgb(0x2f5eb9),
            vcs_added: rgb(0x338555),
            vcs_deleted: rgb(0x6c707e),
            vcs_untracked: rgb(0xc54e58),
            syn_keyword: rgb(0x0033b3),
            syn_string: rgb(0x067d17),
            syn_comment: rgb(0x8c8c8c),
            syn_function: rgb(0x00627a),
        }
    }

    pub fn dark() -> Self {
        Self {
            mode: ThemeMode::Dark,
            frame: rgb(0x26282c),
            island: rgb(0x191a1c),
            elevated: rgb(0x212326),
            popup: rgb(0x26282c),
            ink: rgb(0xd1d3d9),
            ink_strong: rgb(0xdfe1e5),
            ink_secondary: rgb(0x9fa2a8),
            ink_muted: rgb(0x8c8f95),
            ink_faint: rgb(0x5f6269),
            border: rgb(0x26282c),
            border_button: rgb(0x40434a),
            selection: rgb(0x2a4371),
            selection_inactive: rgb(0x2e2f30),
            hover: rgb(0xffffff14),
            accent: rgb(0x3871e1),
            accent_text: rgb(0xffffff),
            danger: rgb(0xf57e84),
            warning: rgb(0xd59637),
            success: rgb(0x6db083),
            info: rgb(0x548af7),
            vcs_modified: rgb(0x70aeff),
            vcs_added: rgb(0x73bd79),
            vcs_deleted: rgb(0x6f737a),
            vcs_untracked: rgb(0xe88f89),
            syn_keyword: rgb(0xcf8e6d),
            syn_string: rgb(0x6aab73),
            syn_comment: rgb(0x7a7e85),
            syn_function: rgb(0x56a8f5),
        }
    }

    pub fn for_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Light => Self::light(),
            ThemeMode::Dark => Self::dark(),
        }
    }
}
