//! 🎯️ Streaming, ordered reduction of squared reprojection residuals.

/// 🚫️ The sparse prefix cannot be represented by complete truthful quality rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PointQualityReductionError;

/// 🧮️ One-pass RMS and observation-count reduction with constant owned state.
#[derive(semio_framework_value::RetireOwned)]
pub struct PointQualityReduction {
    kept: usize,
    point: Option<usize>,
    squared_sum: f64,
    count: u16,
    complete: bool,
    failed: bool,
}

impl PointQualityReduction {
    /// 🌱️ Begins reduction for a nonempty kept sparse prefix.
    pub fn new(kept: usize) -> Option<Self> {
        (kept > 0).then_some(Self { kept, point: None, squared_sum: 0.0, count: 0, complete: false, failed: false })
    }

    fn fail<T>(&mut self) -> Result<T, PointQualityReductionError> {
        self.failed = true;
        Err(PointQualityReductionError)
    }

    fn row(&mut self) -> Result<(f32, u16), PointQualityReductionError> {
        let rms = (self.squared_sum / f64::from(self.count)).sqrt() as f32;
        if self.count == 0 || !rms.is_finite() { return self.fail(); }
        Ok((rms, self.count))
    }

    /// ➕️ Consumes one ordered observation; None marks an invalid residual.
    /// A returned row is complete and corresponds to the next kept sparse point.
    pub fn push(&mut self, point: usize, squared_error: Option<f64>) -> Result<Option<(f32, u16)>, PointQualityReductionError> {
        if self.failed { return Err(PointQualityReductionError); }
        if self.complete { return if point >= self.kept { Ok(None) } else { self.fail() }; }
        if point >= self.kept {
            if self.point != Some(self.kept - 1) { return self.fail(); }
            let row = self.row()?;
            self.complete = true;
            return Ok(Some(row));
        }
        let Some(error) = squared_error.filter(|error| error.is_finite() && *error >= 0.0) else { return self.fail(); };
        let finished = match self.point {
            None if point == 0 => None,
            Some(current) if point == current => None,
            Some(current) if point == current + 1 => Some(self.row()?),
            _ => return self.fail(),
        };
        if self.point != Some(point) { self.point = Some(point); self.squared_sum = 0.0; self.count = 0; }
        let Some(count) = self.count.checked_add(1) else { return self.fail(); };
        let sum = self.squared_sum + error;
        if !sum.is_finite() { return self.fail(); }
        self.count = count;
        self.squared_sum = sum;
        Ok(finished)
    }

    /// 🏁️ Finishes the prefix, rejecting absent rows.
    pub fn finish(&mut self) -> Result<Option<(f32, u16)>, PointQualityReductionError> {
        if self.failed { return Err(PointQualityReductionError); }
        if self.complete { return Ok(None); }
        if self.point != Some(self.kept - 1) { return self.fail(); }
        let row = self.row()?;
        self.complete = true;
        Ok(Some(row))
    }
}
