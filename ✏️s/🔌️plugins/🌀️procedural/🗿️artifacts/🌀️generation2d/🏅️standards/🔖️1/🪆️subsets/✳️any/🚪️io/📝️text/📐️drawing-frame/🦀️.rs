//! 📐️ A drawing's shared framed canvas and translation from evaluated coordinates.

const MARGIN: f64 = 16.0;

#[derive(Default)]
pub struct DrawingExtent {
    corners: Option<[[f64; 2]; 2]>,
}

pub struct DrawingFrame {
    pub canvas: [f64; 2],
    pub translation: [f64; 2],
}

impl DrawingExtent {
    /// 📍️ Incorporates one finite point without allocating or retaining the point.
    pub fn include(&mut self, point: [f64; 2]) -> Result<(), &'static str> {
        if !point.into_iter().all(f64::is_finite) {
            return Err("the drawing contains a non-finite coordinate / die Zeichnung enthält eine nicht endliche Koordinate");
        }
        let [minimum, maximum] = self.corners.get_or_insert([point; 2]);
        for (axis, coordinate) in point.into_iter().enumerate() {
            minimum[axis] = minimum[axis].min(coordinate);
            maximum[axis] = maximum[axis].max(coordinate);
        }
        Ok(())
    }

    /// 🖼️ Projects the exact padded canvas and drawing origin.
    pub fn frame(self) -> Result<DrawingFrame, &'static str> {
        let [minimum, maximum] = self.corners.ok_or("the document evaluates to no drawing / das Dokument ergibt keine Zeichnung")?;
        let canvas = std::array::from_fn(|axis| maximum[axis] - minimum[axis] + 2.0 * MARGIN);
        let translation = minimum.map(|coordinate| MARGIN - coordinate);
        if !canvas.into_iter().chain(translation).all(f64::is_finite) {
            return Err("the drawing exceeds the finite canvas range / die Zeichnung überschreitet den endlichen Seitenbereich");
        }
        Ok(DrawingFrame { canvas, translation })
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
