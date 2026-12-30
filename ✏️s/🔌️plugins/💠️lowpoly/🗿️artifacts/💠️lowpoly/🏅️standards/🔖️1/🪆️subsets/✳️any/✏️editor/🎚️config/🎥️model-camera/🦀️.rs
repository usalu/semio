//! 🎥️ The camera inputs of one exact model window.

#[derive(Clone, Debug, PartialEq)]
pub struct ModelCamera {
    pub position: [f64; 3],
    pub target: [f64; 3],
    pub fov: f64,
    pub view: String,
    pub projection: String,
}

impl Default for ModelCamera {
    fn default() -> Self {
        Self { position: [18.0, -18.0, 12.0], target: [0.0, 0.0, 0.0], fov: 45.0, view: String::new(), projection: String::new() }
    }
}

impl ModelCamera {
    pub fn valid(&self) -> bool {
        self.position.iter().chain(self.target.iter()).all(|value| value.is_finite())
            && self.position != self.target
            && self.fov.is_finite() && self.fov > 0.0 && self.fov < 180.0
            && matches!(self.view.as_str(), "" | "front" | "back" | "left" | "right" | "top" | "bottom")
            && matches!(self.projection.as_str(), "" | "perspective" | "orthographic")
    }
}
