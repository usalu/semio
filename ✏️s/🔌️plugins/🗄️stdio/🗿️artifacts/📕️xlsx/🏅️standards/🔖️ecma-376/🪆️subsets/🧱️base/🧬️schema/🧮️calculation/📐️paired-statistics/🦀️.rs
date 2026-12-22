//! 📐️ Paired worksheet statistics with centered online moments.

use super::*;

pub(super) enum Series<'a> {
    Scalar(Val),
    Area(Area),
    Literal { rows: u32, cols: u32, values: &'a [ArrayLiteral] },
}

impl Series<'_> {
    pub(super) fn shape(&self) -> (u32, u32) {
        match self {
            Self::Scalar(_) => (1, 1),
            Self::Area(area) => (area.rows.1 - area.rows.0 + 1, area.cols.1 - area.cols.0 + 1),
            Self::Literal { rows, cols, .. } => (*rows, *cols),
        }
    }

    pub(super) fn at(&self, calc: &Calc<'_>, row: u32, col: u32) -> Eval<Val> {
        match self {
            Self::Scalar(value) => Ok(value.clone()),
            Self::Area(area) => calc.cell_value(area.first_sheet, area.rows.0 + row, area.cols.0 + col),
            Self::Literal { cols, values, .. } => literal_value(values.get((row * *cols + col) as usize).ok_or(VALUE)?),
        }
    }
}

#[derive(Default)]
struct Moments {
    count: u64,
    origin: Option<(f64, f64)>,
    mean_x: f64,
    mean_y: f64,
    xx: f64,
    yy: f64,
    xy: f64,
}

impl Moments {
    fn add(&mut self, x: f64, y: f64) {
        let (origin_x, origin_y) = *self.origin.get_or_insert((x, y));
        let (x, y) = (x - origin_x, y - origin_y);
        self.count += 1;
        let (dx, dy) = (x - self.mean_x, y - self.mean_y);
        self.mean_x += dx / self.count as f64;
        self.mean_y += dy / self.count as f64;
        self.xx += dx * (x - self.mean_x);
        self.yy += dy * (y - self.mean_y);
        self.xy += dx * (y - self.mean_y);
    }
}

impl Calc<'_> {
    pub(super) fn paired_series<'a>(&self, home: usize, argument: Option<&'a Option<Expr>>) -> Eval<Series<'a>> {
        let expression = argument.and_then(Option::as_ref).ok_or(VALUE)?;
        if let Expr::Array { rows, cols, values } = expression {
            return Ok(Series::Literal { rows: *rows as u32, cols: *cols as u32, values });
        }
        match self.operand(home, expression)? {
            Operand::Value(value) => Ok(Series::Scalar(value)),
            Operand::Area(area) if area.first_sheet == area.last_sheet => Ok(Series::Area(area)),
            Operand::Area(_) => Err(Fail::Unsupported),
        }
    }

    pub(super) fn paired_squares(&self, home: usize, name: &str, arguments: &[Option<Expr>]) -> Eval<Val> {
        let [left, right] = arguments else { return Err(VALUE) };
        let left = self.paired_series(home, Some(left))?;
        let right = self.paired_series(home, Some(right))?;
        let (left_rows, left_cols) = left.shape();
        let (right_rows, right_cols) = right.shape();
        let size = u64::from(left_rows) * u64::from(left_cols);
        if size != u64::from(right_rows) * u64::from(right_cols) { return Err(NA); }
        if size > 100_000 { return Err(Fail::Unsupported); }
        self.spend(size as usize)?;
        let mut sum = 0.0;
        for index in 0..size as u32 {
            let left = left.at(self, index / left_cols, index % left_cols)?;
            let right = right.at(self, index / right_cols, index % right_cols)?;
            if let (Val::Num(x), Val::Num(y)) = (left, right) {
                sum += match name {
                    "SUMX2MY2" => (x - y) * (x + y),
                    "SUMX2PY2" => x * x + y * y,
                    _ => (x - y) * (x - y),
                };
            }
        }
        finite(sum)
    }

    pub(super) fn paired_statistics(&self, home: usize, name: &str, arguments: &[Option<Expr>]) -> Eval<Val> {
        let forecast = matches!(name, "FORECAST" | "FORECAST.LINEAR");
        if arguments.len() != if forecast { 3 } else { 2 } { return Err(VALUE); }
        let point = if forecast { Some(self.argument(home, arguments, 0)?.number()?) } else { None };
        let offset = usize::from(forecast);
        let y = self.paired_series(home, arguments.get(offset))?;
        let x = self.paired_series(home, arguments.get(offset + 1))?;
        let (rows, cols) = x.shape();
        let (y_rows, y_cols) = y.shape();
        let size = u64::from(rows) * u64::from(cols);
        if size != u64::from(y_rows) * u64::from(y_cols) { return Err(NA); }
        if (rows, cols) != (y_rows, y_cols) { return Err(Fail::Unsupported); }
        if size > 100_000 { return Err(Fail::Unsupported); }
        self.spend(size as usize)?;
        let mut moments = Moments::default();
        for row in 0..rows {
            for col in 0..cols {
                let left = x.at(self, row, col)?;
                let right = y.at(self, row, col)?;
                if let (Val::Num(x), Val::Num(y)) = (left, right) { moments.add(x, y); }
            }
        }
        let n = moments.count;
        if !moments.xx.is_finite() || !moments.yy.is_finite() || !moments.xy.is_finite() || !moments.mean_x.is_finite() || !moments.mean_y.is_finite() { return Err(NUM); }
        match name {
            "COVAR" | "COVARIANCE.P" if n == 0 => Err(DIV0),
            "COVAR" | "COVARIANCE.P" => finite(moments.xy / n as f64),
            "COVARIANCE.S" if n < 2 => Err(DIV0),
            "COVARIANCE.S" => finite(moments.xy / (n - 1) as f64),
            "CORREL" | "PEARSON" | "RSQ" if n == 0 || moments.xx <= 0.0 || moments.yy <= 0.0 => Err(DIV0),
            "CORREL" | "PEARSON" | "RSQ" => {
                let (sx, sy) = (moments.xx.sqrt(), moments.yy.sqrt());
                let correlation = ((moments.xy / sx.max(sy)) / sx.min(sy)).clamp(-1.0, 1.0);
                finite(if name == "RSQ" { correlation * correlation } else { correlation })
            }
            "SLOPE" | "INTERCEPT" | "STEYX" | "FORECAST" | "FORECAST.LINEAR" if n == 0 || moments.xx <= 0.0 => Err(DIV0),
            "SLOPE" => finite(moments.xy / moments.xx),
            "INTERCEPT" => {
                let (origin_x, origin_y) = moments.origin.ok_or(DIV0)?;
                let slope = moments.xy / moments.xx;
                finite((origin_y + moments.mean_y) - slope * (origin_x + moments.mean_x))
            }
            "STEYX" if n < 3 => Err(DIV0),
            "STEYX" => {
                let direct = (moments.xy / moments.xx) * moments.xy;
                let explained = if direct.is_finite() { direct } else { let projected = moments.xy / moments.xx.sqrt(); projected * projected };
                if !explained.is_finite() { return Err(NUM); }
                finite(((moments.yy - explained).max(0.0) / (n - 2) as f64).sqrt())
            }
            "FORECAST" | "FORECAST.LINEAR" => {
                let (origin_x, origin_y) = moments.origin.ok_or(DIV0)?;
                finite(origin_y + moments.mean_y + (moments.xy / moments.xx) * ((point.ok_or(VALUE)? - origin_x) - moments.mean_x))
            }
            _ => Err(Fail::Unsupported),
        }
    }
}
