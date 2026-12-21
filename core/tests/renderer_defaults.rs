//! The `Renderer` trait's default AA primitives reach `blend_row` for
//! shapes on screen.

use rlvgl_core::raster::PointF;
use rlvgl_core::renderer::Renderer;
use rlvgl_core::widget::{Color, Rect};

const WHITE: Color = Color(255, 255, 255, 255);

/// Records only what `blend_row` gets: everything else uses the defaults.
#[derive(Default)]
struct Rows(Vec<(i32, i32, Vec<u8>)>);

impl Renderer for Rows {
    fn fill_rect(&mut self, _rect: Rect, _color: Color) {}
    fn draw_text(&mut self, _position: (i32, i32), _text: &str, _color: Color) {}
    fn blend_row(&mut self, x: i32, y: i32, _color: Color, coverage: &[u8]) {
        self.0.push((x, y, coverage.to_vec()));
    }
}

impl Rows {
    fn covered(&self, px: i32, py: i32) -> u8 {
        self.0
            .iter()
            .filter(|(x, y, c)| *y == py && px >= *x && px < *x + c.len() as i32)
            .map(|(x, _, c)| c[(px - x) as usize])
            .max()
            .unwrap_or(0)
    }
}

#[test]
fn stroke_line_aa_default_draws_on_screen_lines() {
    let mut r = Rows::default();
    r.stroke_line_aa(PointF::new(10.0, 20.5), PointF::new(90.0, 20.5), 3.0, WHITE);
    assert!(
        !r.0.is_empty(),
        "a horizontal line on screen produced no rows"
    );
    assert_eq!(r.covered(50, 20), 255);
    assert_eq!(r.covered(50, 30), 0);

    let mut r = Rows::default();
    r.stroke_line_aa(PointF::new(5.0, 5.0), PointF::new(60.0, 70.0), 2.0, WHITE);
    assert!(
        r.covered(32, 37) > 0,
        "the middle of a diagonal line is not covered"
    );
}

#[test]
fn stroke_line_aa_default_covers_the_whole_line() {
    // Every row the line spans gets coverage, up to its endpoints.
    let mut r = Rows::default();
    r.stroke_line_aa(
        PointF::new(100.5, 3.0),
        PointF::new(100.5, 400.0),
        4.0,
        WHITE,
    );
    for y in 4..399 {
        assert_eq!(r.covered(100, y), 255, "row {y}");
    }
}

#[test]
fn stroke_line_aa_default_survives_extreme_inputs() {
    // Neither case can produce a visible pixel, and neither may overflow
    // i32 while the default builds its clip (debug builds check overflow).
    // A negative width draws nothing.
    let mut r = Rows::default();
    r.stroke_line_aa(
        PointF::new(10.0, 10.0),
        PointF::new(90.0, 40.0),
        f32::NEG_INFINITY,
        WHITE,
    );
    assert!(r.0.is_empty(), "a line of width -inf produced rows");

    // A short line at x = i32::MIN lies outside any framebuffer.
    let x = i32::MIN as f32;
    let mut r = Rows::default();
    r.stroke_line_aa(
        PointF::new(x, 10.5),
        PointF::new(x + 1024.0, 10.5),
        2.0,
        WHITE,
    );
    assert!(r.0.is_empty(), "a line at x = i32::MIN produced rows");
}
