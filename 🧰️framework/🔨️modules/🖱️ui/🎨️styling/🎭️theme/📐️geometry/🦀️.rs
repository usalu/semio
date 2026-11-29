// #region geometry
//! 📐️ Axis-aligned rectangles for layout and hit testing.

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    pub fn contains(&self, px: f32, py: f32) -> bool {
        px >= self.x && py >= self.y && px < self.x + self.w && py < self.y + self.h
    }

    pub fn intersection(&self, other: Rect) -> Option<Self> {
        let x = self.x.max(other.x);
        let y = self.y.max(other.y);
        let w = (self.x + self.w).min(other.x + other.w) - x;
        let h = (self.y + self.h).min(other.y + other.h) - y;
        (w > 0.0 && h > 0.0).then(|| Self::new(x, y, w, h))
    }

    pub fn inset(&self, amount: f32) -> Self {
        Self { x: self.x + amount, y: self.y + amount, w: (self.w - amount * 2.0).max(0.0), h: (self.h - amount * 2.0).max(0.0) }
    }
}
// #endregion geometry
