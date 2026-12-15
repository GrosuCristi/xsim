//! A snapshot of everything the canvas paints in one frame.

use crate::camera::{Camera, Viewport};
use crate::canvas::palette::Palette;
use crate::model::geometry::{Rect, Vec2};
use crate::model::hit_test::BoxMode;
use crate::model::selection::{ObjectRef, Selection};
use gpui_kit::CursorStyle;
use std::collections::BTreeSet;
use std::sync::Arc;
use xsim_project::{Connectivity, Id, Orientation, PartKind, Point, Schematic};

/// A part following the mouse in placement mode.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ghost {
    pub kind: PartKind,
    pub position: Point,
    pub orientation: Orientation,
}

/// The net under the probe, highlighted while probing.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NetHighlight {
    pub wires: BTreeSet<Id>,
    pub points: Vec<Point>,
}

/// The selection rectangle being dragged.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoxSelection {
    pub rect: Rect,
    pub mode: BoxMode,
}

/// When the canvas should fit the camera to the drawing before painting.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AutoFit {
    /// Keep the camera.
    Off,
    /// Fit now (first show of a view the user never moved).
    Now(Option<Rect>),
    /// Fit whenever the canvas changes size (the user has not moved the view).
    OnResize(Option<Rect>),
}

/// Everything painted in one frame.
pub struct Scene {
    pub schematic: Arc<Schematic>,
    pub connectivity: Arc<Connectivity>,
    pub camera: Camera,
    pub auto_fit: AutoFit,
    pub selection: Selection,
    pub hovered: Option<ObjectRef>,
    pub net_highlight: Option<NetHighlight>,
    pub ghost: Option<Ghost>,
    /// Committed vertices plus the rubber-band route to the mouse.
    pub wire_preview: Vec<Point>,
    pub box_selection: Option<BoxSelection>,
    /// World position of the dragged probe glyph.
    pub probe_glyph: Option<Vec2>,
    pub cursor: CursorStyle,
    pub palette: Palette,
}

/// The camera and viewport of the frame being painted.
#[derive(Debug, Clone, Copy)]
pub struct Frame {
    pub camera: Camera,
    pub viewport: Viewport,
}

impl Frame {
    /// Screen position of a world point.
    pub fn screen(&self, world: Vec2) -> Vec2 {
        self.camera.to_screen(&self.viewport, world)
    }

    /// Screen position of a grid point.
    pub fn grid(&self, p: Point) -> Vec2 {
        self.screen(Vec2::from_grid(p))
    }

    /// Pixels per grid unit. Sizes on the canvas are fractions of a grid
    /// unit, the dot pitch (D22): a two-pin part is eight units long.
    pub fn scale(&self) -> f32 {
        self.camera.scale(&self.viewport)
    }

    /// Wire pen width in pixels.
    pub fn wire_width(&self) -> f32 {
        (self.scale() * 0.2).clamp(1.4, 3.0)
    }

    /// Junction dot radius in pixels.
    pub fn junction_radius(&self) -> f32 {
        (self.scale() * 0.4).clamp(2.6, 6.0)
    }

    /// Font size in pixels of text `units` grid units tall. Text belongs to
    /// the drawing, so it grows and shrinks with the zoom like the symbols
    /// (D27).
    pub fn text_size(&self, units: f32) -> f32 {
        font_size_step(units * self.scale())
    }

    /// Whether text is large enough to be worth drawing.
    pub fn shows_text(&self) -> bool {
        self.scale() >= 3.5
    }
}

/// Ratio between neighbouring font sizes on the canvas.
const FONT_SIZE_RATIO: f32 = 1.02;

/// `size` rounded to the nearest power of [`FONT_SIZE_RATIO`], at most 1 %
/// away. GPUI keeps the glyphs of every font size it has ever drawn, so a
/// smooth zoom must pass through a limited set of sizes.
fn font_size_step(size: f32) -> f32 {
    let step = (size.ln() / FONT_SIZE_RATIO.ln()).round();
    FONT_SIZE_RATIO.powf(step)
}

#[cfg(test)]
mod tests {
    use super::Frame;
    use crate::camera::{Camera, MAX_ZOOM, MIN_ZOOM, Viewport};
    use crate::model::geometry::Vec2;
    use std::collections::BTreeSet;

    fn frame(zoom: f32, ui_scale: f32) -> Frame {
        Frame {
            camera: Camera {
                center: Vec2::default(),
                zoom,
            },
            viewport: Viewport {
                origin: Vec2::default(),
                size: Vec2::new(800.0, 600.0),
                ui_scale,
            },
        }
    }

    /// D27: text keeps its size relative to the parts at every zoom, and a
    /// smooth zoom uses a limited number of font sizes.
    #[test]
    fn text_scales_with_the_zoom() {
        const UNITS: f32 = 1.2;
        const FRAMES: usize = 5000;
        for ui_scale in [0.75, 1.0, 2.0] {
            let mut sizes = BTreeSet::new();
            for i in 0..=FRAMES {
                let t = i as f32 / FRAMES as f32;
                let frame = frame(MIN_ZOOM + (MAX_ZOOM - MIN_ZOOM) * t, ui_scale);
                let size = frame.text_size(UNITS);
                let relative = size / (UNITS * frame.scale());
                assert!((relative - 1.0).abs() < 0.011, "{relative} at {frame:?}");
                sizes.insert(size.to_bits());
            }
            assert!(sizes.len() < 200, "{} font sizes", sizes.len());
        }
    }
}
