//! The tint of a mounted `Svg` follows a signal: moving it repaints the drawing
//! in place.

use std::time::Duration;

use hydrolysis_m3::Material3;
use waterui::ViewExt as _;
use waterui_core::reactive::binding;
use waterui_graphics::color::Color;
use waterui_svg::Svg;
use waterui_testing::ui;

const TINTED_ICON: &str = include_str!("data/tinted_icon.svg");

#[test]
fn a_tint_that_changes_repaints_the_mounted_drawing() {
    let tint = binding(Color::srgb(224, 64, 0));
    let mut app = ui()
        .viewport(192, 64)
        .theme(Material3::defaults())
        .mount_offscreen({
            let tint = tint.clone();
            move || {
                Svg::new(TINTED_ICON)
                    .viewbox(96.0, 32.0)
                    .foreground(tint.clone())
            }
        });
    let orange = app.snapshot();

    tint.set(Color::srgb(0, 112, 128));
    app.pump_for(Duration::from_millis(16));
    let teal = app.snapshot();

    assert_ne!(
        orange.rgba8(),
        teal.rgba8(),
        "updating the foreground signal must repaint the mounted SVG"
    );
    let has_orange_to_teal_shift = orange
        .rgba8()
        .as_chunks::<4>()
        .0
        .iter()
        .zip(teal.rgba8().as_chunks::<4>().0.iter())
        .any(|(before, after)| {
            u16::from(before[0]) > u16::from(before[2]) + 64
                && u16::from(after[2]) > u16::from(after[0]) + 64
        });
    assert!(
        has_orange_to_teal_shift,
        "expected tinted SVG pixels to shift from orange to teal"
    );
}
