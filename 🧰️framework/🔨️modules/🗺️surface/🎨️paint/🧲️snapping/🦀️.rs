//! 🧲️ Snapping of a document point to guides, canvas edges and centre, layer edges and the grid; the twin of `🟦️.ts`.
//! Pure: the caller hands in the lines it wants to snap to, one axis never influences the other.

/// 🎯️ How near, in screen pixels, a line has to be to catch a point.
pub const SNAP_SCREEN_TOLERANCE: f64 = 8.0;

/// 📏️ The direction of a guide line: a horizontal guide lies at `y = position`, a vertical one at `x = position`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuideAxis {
    Horizontal,
    Vertical,
}

impl GuideAxis {
    /// 🏷️ The wire name of the axis.
    pub fn name(self) -> &'static str {
        match self {
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
        }
    }

    /// 🔎️ The axis a wire name stands for.
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "horizontal" => Some(Self::Horizontal),
            "vertical" => Some(Self::Vertical),
            _ => None,
        }
    }

    /// 🧭️ The coordinate (`0` for x, `1` for y) a guide of this axis fixes.
    pub fn coordinate(self) -> usize {
        match self {
            Self::Horizontal => 1,
            Self::Vertical => 0,
        }
    }
}

/// 📐️ One guide line in document space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Guide {
    pub axis: GuideAxis,
    pub position: f64,
}

/// ▭️ An axis-aligned box in document space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SnapBox {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// 🧺️ What a point can snap to; a caller leaves out whatever is switched off.
#[derive(Clone, Copy, Debug, Default)]
pub struct SnapScene<'a> {
    pub canvas: Option<SnapBox>,
    pub guides: &'a [Guide],
    pub layers: &'a [SnapBox],
    pub grid: Option<f64>,
}

/// 📍️ A snapped point and, per coordinate, the line that caught it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Snapped {
    pub point: [f64; 2],
    pub lines: [Option<f64>; 2],
}

/// 🧲️ The lines of one scene at one zoom, ready to snap many points.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Snapper {
    lines: [Vec<f64>; 2],
    grid: Option<f64>,
    tolerance: f64,
}

impl Snapper {
    /// 🏗️ Collects guides, canvas edges and centre and layer edges, in that order of precedence.
    pub fn new(scene: &SnapScene<'_>, zoom: f64) -> Self {
        let mut lines = [Vec::new(), Vec::new()];
        for guide in scene.guides {
            lines[guide.axis.coordinate()].push(guide.position);
        }
        if let Some(canvas) = scene.canvas {
            lines[0].extend([canvas.x, canvas.x + canvas.width / 2.0, canvas.x + canvas.width]);
            lines[1].extend([canvas.y, canvas.y + canvas.height / 2.0, canvas.y + canvas.height]);
        }
        for layer in scene.layers {
            lines[0].extend([layer.x, layer.x + layer.width]);
            lines[1].extend([layer.y, layer.y + layer.height]);
        }
        Self { lines, grid: scene.grid.filter(|spacing| *spacing > 0.0), tolerance: SNAP_SCREEN_TOLERANCE / zoom.max(f64::EPSILON) }
    }

    /// ⛔️ A snapper that leaves every point where it is.
    pub fn off() -> Self {
        Self::default()
    }

    fn catch(&self, value: f64, coordinate: usize) -> Option<f64> {
        let grid = self.grid.map(|spacing| (value / spacing + 0.5).floor() * spacing);
        let mut best: Option<(f64, f64)> = None;
        for line in self.lines[coordinate].iter().copied().chain(grid) {
            let distance = (line - value).abs();
            if distance <= self.tolerance && best.is_none_or(|(nearest, _)| distance < nearest) {
                best = Some((distance, line));
            }
        }
        best.map(|(_, line)| line)
    }

    /// 📍️ Snaps both coordinates of a point and reports the lines used.
    pub fn resolve(&self, point: [f64; 2]) -> Snapped {
        let lines = [self.catch(point[0], 0), self.catch(point[1], 1)];
        Snapped { point: [lines[0].unwrap_or(point[0]), lines[1].unwrap_or(point[1])], lines }
    }

    /// 🧲️ The snapped point, the shape of the gesture hook `snap(point) -> point`.
    pub fn snap(&self, point: [f64; 2]) -> [f64; 2] {
        self.resolve(point).point
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
