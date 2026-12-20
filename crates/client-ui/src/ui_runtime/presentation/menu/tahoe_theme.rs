//! Tahoe / Vanilla UI theme definitions.
//! Kept in a standalone module to avoid merge conflicts with upstream Cinnabar.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum UiStyle {
    #[default]
    Tahoe,
    Vanilla,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Palette {
    pub canvas: [u8; 4],
    pub top_bar: [u8; 4],
    pub sidebar: [u8; 4],
    pub panel: [u8; 4],
    pub panel_alt: [u8; 4],
    pub panel_raised: [u8; 4],
    pub border: [u8; 4],
    pub button: [u8; 4],
    pub button_focused: [u8; 4],
    pub button_hovered: [u8; 4],
    pub button_pressed: [u8; 4],
    pub text: [u8; 4],
    pub muted: [u8; 4],
    pub subtle: [u8; 4],
    pub accent: [u8; 4],
    pub success: [u8; 4],
    pub danger: [u8; 4],
    pub scrim: [u8; 4],
}

pub(super) const VANILLA_PALETTE: Palette = Palette {
    canvas: super::tokens::CANVAS,
    top_bar: super::tokens::TOP_BAR,
    sidebar: super::tokens::SIDEBAR,
    panel: super::tokens::PANEL,
    panel_alt: super::tokens::PANEL_ALT,
    panel_raised: super::tokens::PANEL_RAISED,
    border: super::tokens::BORDER,
    button: super::tokens::BUTTON,
    button_focused: super::tokens::BUTTON_FOCUSED,
    button_hovered: super::tokens::BUTTON_HOVERED,
    button_pressed: super::tokens::BUTTON_PRESSED,
    text: super::tokens::TEXT,
    muted: super::tokens::MUTED,
    subtle: super::tokens::SUBTLE,
    accent: super::tokens::ACCENT,
    success: super::tokens::SUCCESS,
    danger: super::tokens::DANGER,
    scrim: super::tokens::SCRIM,
};

pub(super) const TAHOE_PALETTE: Palette = Palette {
    canvas: [0, 0, 0, 255],
    top_bar: [8, 8, 8, 255],
    sidebar: [6, 6, 6, 255],
    panel: [14, 14, 14, 252],
    panel_alt: [20, 20, 20, 252],
    panel_raised: [28, 28, 28, 255],
    border: [48, 48, 48, 255],
    button: [24, 24, 24, 255],
    button_focused: [52, 52, 52, 255],
    button_hovered: [40, 40, 40, 255],
    button_pressed: [68, 68, 68, 255],
    text: [255, 255, 255, 255],
    muted: [168, 168, 168, 255],
    subtle: [112, 112, 112, 255],
    accent: [255, 255, 255, 255],
    success: [100, 210, 137, 255],
    danger: [230, 101, 105, 255],
    scrim: [0, 0, 0, 220],
};

pub(super) const fn palette(style: UiStyle) -> Palette {
    match style {
        UiStyle::Tahoe => TAHOE_PALETTE,
        UiStyle::Vanilla => VANILLA_PALETTE,
    }
}

pub(super) fn active_style() -> UiStyle {
    match std::env::var("TAHOE_UI_STYLE").as_deref() {
        Ok("vanilla") | Ok("Vanilla") => UiStyle::Vanilla,
        _ => UiStyle::Tahoe,
    }
}

pub(super) fn active_palette() -> Palette {
    palette(active_style())
}
