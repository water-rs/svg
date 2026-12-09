//! Visual gallery previews for `waterui-svg`.

use waterui::graphics::color::Srgb;
use waterui::prelude::*;
use waterui::preview;
use waterui_svg::Svg;

const STROKED_ICON: &str = include_str!("../../../tests/data/stroked_icon.svg");
const PAINTED_ICON: &str = include_str!("../../../tests/data/painted_icon.svg");
const PAINT_TRANSFORM_ICON: &str = include_str!("../../../tests/data/paint_transform_icon.svg");
const TINTED_ICON: &str = include_str!("../../../tests/data/tinted_icon.svg");
#[cfg(feature = "text")]
const GENERIC_FAMILY_TEXT: &str = include_str!("../../../tests/data/text_generic_family.svg");
#[cfg(feature = "text")]
const NAMED_FAMILY_TEXT: &str = include_str!("../../../tests/data/text_named_family.svg");
#[cfg(feature = "text")]
const ROBOTO: &[u8] = include_bytes!("../../../tests/fonts/Roboto-Regular.ttf");

const ORANGE: Srgb = Srgb::new(0.9, 0.25, 0.0);
const TEAL: Srgb = Srgb::new(0.0, 0.45, 0.5);

#[cfg(feature = "text")]
fn bundled_roboto_fonts() -> std::sync::Arc<waterui_svg::usvg::fontdb::Database> {
    let mut fonts = waterui_svg::usvg::fontdb::Database::new();
    fonts.load_font_data(ROBOTO.to_vec());
    fonts.set_sans_serif_family("Roboto");
    std::sync::Arc::new(fonts)
}

#[preview(width = 192, height = 192)]
fn stroked() -> impl View {
    Svg::new(STROKED_ICON).size(192.0, 192.0)
}

#[preview(width = 192, height = 192)]
fn painted() -> impl View {
    Svg::new(PAINTED_ICON).size(192.0, 192.0)
}

#[preview(width = 384, height = 192)]
fn paint_transform() -> impl View {
    Svg::new(PAINT_TRANSFORM_ICON).size(384.0, 192.0)
}

#[preview(width = 384, height = 128)]
fn tinted_orange() -> impl View {
    Svg::new(TINTED_ICON)
        .viewbox(96.0, 32.0)
        .foreground(ORANGE)
        .size(384.0, 128.0)
}

#[preview(width = 384, height = 128)]
fn tinted_teal() -> impl View {
    Svg::new(TINTED_ICON)
        .viewbox(96.0, 32.0)
        .foreground(TEAL)
        .size(384.0, 128.0)
}

#[preview(width = 192, height = 192)]
fn path_filled() -> impl View {
    Svg::from_path(
        "M12 2L15.09 8.26L22 9.27L17 14.14L18.18 21.02L12 17.77L5.82 21.02L7 14.14L2 9.27L8.91 8.26Z",
        24.0,
        24.0,
    )
    .foreground(ORANGE)
    .size(192.0, 192.0)
}

#[preview(width = 192, height = 192)]
fn path_stroked() -> impl View {
    Svg::from_path("M3 12h18M3 6h18M3 18h18", 24.0, 24.0)
        .stroked()
        .foreground(TEAL)
        .size(192.0, 192.0)
}

#[cfg(feature = "text")]
#[preview(width = 288, height = 96)]
fn text_generic_family() -> impl View {
    Svg::new(GENERIC_FAMILY_TEXT)
        .fonts(bundled_roboto_fonts())
        .size(288.0, 96.0)
}

#[cfg(feature = "text")]
#[preview(width = 288, height = 96)]
fn text_named_family() -> impl View {
    Svg::new(NAMED_FAMILY_TEXT)
        .fonts(bundled_roboto_fonts())
        .size(288.0, 96.0)
}
