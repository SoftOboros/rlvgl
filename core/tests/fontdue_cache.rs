//! `FontdueFont` reads glyphs row by row and asks for line metrics often:
//! both must come from the cached font, and match a direct rasterization.
#![cfg(feature = "fontdue")]

use rlvgl_core::font::FontMetrics;
use rlvgl_core::plugins::fontdue::{FontdueFont, line_metrics, rasterize_glyph};

const FONT_DATA: &[u8] = include_bytes!("../../assets/fonts/DejaVuSans.ttf");

#[test]
fn coverage_rows_match_the_rasterized_glyph() {
    let font = FontdueFont::new(FONT_DATA, 24.0);
    for ch in ['A', 'g', 'W', 'A'] {
        let (metrics, bitmap) = rasterize_glyph(FONT_DATA, ch, 24.0).unwrap();
        let mut row = vec![0u8; metrics.width];
        for y in 0..metrics.height {
            assert!(font.glyph_coverage_row(ch, y as u16, 0, &mut row));
            assert_eq!(
                row,
                bitmap[y * metrics.width..(y + 1) * metrics.width],
                "{ch} row {y}"
            );
        }
    }
}

#[test]
fn invalid_font_data_is_an_error_not_a_panic() {
    let junk = [0u8; 64];
    assert!(rasterize_glyph(&junk, 'A', 16.0).is_err());
    assert!(line_metrics(&junk, 16.0).is_err());
    assert!(FontdueFont::new(&junk, 16.0).glyph_metrics('A').is_none());
}

#[test]
#[ignore]
fn bench_text_rows() {
    let font = FontdueFont::new(FONT_DATA, 32.0);
    let mut row = [0u8; 64];
    let t = std::time::Instant::now();
    for _ in 0..5 {
        for ch in "Hello, world".chars() {
            let _ = font.line_metrics();
            let h = font.glyph_metrics(ch).map_or(0, |g| g.height);
            for y in 0..h {
                font.glyph_coverage_row(ch, y, 0, &mut row);
            }
        }
    }
    println!("{:?} per text", t.elapsed() / 5);
}
