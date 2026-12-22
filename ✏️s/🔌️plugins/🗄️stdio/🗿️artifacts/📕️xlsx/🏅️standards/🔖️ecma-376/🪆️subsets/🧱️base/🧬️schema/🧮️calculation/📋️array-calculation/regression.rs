//! 📉️ Fits bounded worksheet regressions by twice-orthogonalized QR factorization.

use super::{finite, Eval, Expr, Fail, Matrix, ShapeContext, NA, NUM, VALUE};
use super::super::super::REF;

const MAX_PREDICTORS: usize = 32;

#[derive(Clone, Copy)]
enum Observations { Flat, Rows, Columns }

fn columns(matrix: Matrix, layout: Observations) -> Eval<Vec<Vec<f64>>> {
    let values = matrix.numbers()?;
    match layout {
        Observations::Flat => Ok(vec![values]),
        Observations::Rows => Ok((0..matrix.cols).map(|column| values[column..].iter().step_by(matrix.cols).copied().collect()).collect()),
        Observations::Columns => Ok(values.chunks(matrix.cols).map(<[f64]>::to_vec).collect()),
    }
}

fn dot(left: &[f64], right: &[f64]) -> f64 {
    left.iter().zip(right).fold(0.0, |sum, (left,right)| left.mul_add(*right,sum))
}

fn subtract(vector: &mut [f64], direction: &[f64], amount: f64) {
    for (value, axis) in vector.iter_mut().zip(direction) { *value = (-amount).mul_add(*axis, *value); }
}

fn normalized(sample: &[f64], intercept: bool) -> (f64, f64, Vec<f64>) {
    let magnitude = sample.iter().map(|value| value.abs()).fold(0.0,f64::max);
    let scale = if magnitude == 0.0 { 1.0 } else { magnitude };
    let mut values: Vec<_> = sample.iter().map(|value| value / scale).collect();
    let mean = if intercept { values.iter().sum::<f64>() / values.len() as f64 } else { 0.0 };
    for value in &mut values { *value -= mean; }
    (scale, mean, values)
}

struct LinearFit {
    scales: Vec<f64>,
    means: Vec<f64>,
    y_scale: f64,
    y_mean: f64,
    selected: Vec<usize>,
    coefficients: Vec<f64>,
    triangular: Vec<Vec<f64>>,
    total: f64,
    residual: f64,
    count: usize,
    intercept: bool,
}

impl LinearFit {
    fn fit(response: &[f64], columns: &[Vec<f64>], intercept: bool) -> Self {
        let (y_scale, y_mean, response) = normalized(response, intercept);
        let count = response.len();
        let predictors = columns.len();
        let mut scales = Vec::with_capacity(predictors);
        let mut means = Vec::with_capacity(predictors);
        let mut basis: Vec<Vec<f64>> = Vec::new();
        let mut projections = Vec::new();
        let mut selected = Vec::new();
        let mut triangular: Vec<Vec<f64>> = Vec::new();
        let tolerance = 16.0 * f64::EPSILON * count.max(predictors) as f64;
        for (index, column) in columns.iter().enumerate() {
            let (scale, mean, mut vector) = normalized(column, intercept);
            scales.push(scale);
            means.push(mean);
            let mut projected = vec![0.0; basis.len()];
            let original = dot(&vector,&vector).sqrt();
            for _ in 0..2 {
                for (axis, accumulated) in basis.iter().zip(&mut projected) {
                    let part = dot(axis,&vector);
                    *accumulated += part;
                    subtract(&mut vector,axis,part);
                }
            }
            let length = dot(&vector,&vector).sqrt();
            if length <= original * tolerance || basis.len() >= count - usize::from(intercept) { continue; }
            for (row, value) in triangular.iter_mut().zip(projected) { row.push(value); }
            let mut row = vec![0.0; basis.len()];
            row.push(length);
            triangular.push(row);
            for value in &mut vector { *value /= length; }
            projections.push(dot(&vector,&response));
            basis.push(vector);
            selected.push(index);
        }
        let total = dot(&response,&response);
        let mut residual = response;
        for (axis, projected) in basis.iter().zip(&projections) { subtract(&mut residual,axis,*projected); }
        let residual = dot(&residual,&residual);
        let mut coefficients = vec![0.0; predictors];
        for row in (0..selected.len()).rev() {
            let rest: f64 = (row+1..selected.len()).map(|col| triangular[row][col] * coefficients[selected[col]]).sum();
            coefficients[selected[row]] = (projections[row] - rest) / triangular[row][row];
        }
        Self { scales, means, y_scale, y_mean, selected, coefficients, triangular, total, residual, count, intercept }
    }

    fn predict(&self, columns: &[Vec<f64>], observation: usize) -> f64 {
        let normalized = self.selected.iter().fold(self.y_mean, |prediction, &column| {
            let value = columns[column][observation] / self.scales[column] - self.means[column];
            self.coefficients[column].mul_add(value, prediction)
        });
        normalized * self.y_scale
    }

    fn covariance_length(&self, input: impl Fn(usize) -> f64) -> f64 {
        let mut solved = Vec::with_capacity(self.selected.len());
        for (row, column) in self.selected.iter().enumerate() {
            let accumulated = solved.iter().enumerate().fold(0.0, |sum, (previous, value)| {
                self.triangular[previous][row].mul_add(*value, sum)
            });
            solved.push((input(*column) - accumulated) / self.triangular[row][row]);
        }
        dot(&solved,&solved)
    }

    fn report(self, stats: bool, exponential: bool) -> Eval<Matrix> {
        let predictors = self.coefficients.len();
        let prediction = |value: f64| finite(if exponential { value.exp() } else { value });
        let rank = self.selected.len();
        let degrees = self.count - rank - usize::from(self.intercept);
        let model = (self.total - self.residual).max(0.0);
        let variance = self.residual / degrees as f64;
        let standard_error = variance.sqrt() * self.y_scale;
        Matrix::new(if stats { 5 } else { 1 }, predictors + 1, |row, col| {
            match (row, col) {
                (0, col) if col == predictors => prediction((self.y_mean - dot(&self.means,&self.coefficients)) * self.y_scale),
                (0, col) => {
                    let predictor = predictors - 1 - col;
                    prediction((self.coefficients[predictor] / self.scales[predictor]) * self.y_scale)
                }
                (1, col) if col == predictors && !self.intercept => Err(NA),
                (1, col) if col == predictors => finite(standard_error * (1.0 / self.count as f64 + self.covariance_length(|index| self.means[index])).sqrt()),
                (1, col) => {
                    let predictor = predictors - 1 - col;
                    if !self.selected.contains(&predictor) { return finite(0.0); }
                    finite((standard_error / self.scales[predictor]) * self.covariance_length(|index| f64::from(u8::from(index == predictor))).sqrt())
                }
                (2, 0) => finite(if self.total == 0.0 { 1.0 } else { (model / self.total).clamp(0.0,1.0) }),
                (2, 1) => finite(standard_error),
                (3, 0) => finite(model / (rank as f64 * variance)),
                (3, 1) => finite(degrees as f64),
                (4, 0) => finite((model * self.y_scale) * self.y_scale),
                (4, 1) => finite((self.residual * self.y_scale) * self.y_scale),
                _ => Err(NA),
            }
        })
    }
}

impl ShapeContext<'_, '_> {
    pub(super) fn regression(&self, name: &str, arguments: &[Option<Expr>], remaining: &mut usize) -> Eval<Matrix> {
        let argument = |index: usize| arguments.get(index).and_then(Option::as_ref);
        let response = self.input(argument(0).ok_or(VALUE)?, remaining)?;
        let original = (response.rows,response.cols);
        let known = argument(1).map(|argument|self.input(argument,remaining)).transpose()?;
        let (layout, data) = if let Some(known) = known {
            let layout = if original == (known.rows,known.cols) { Observations::Flat }
                else if response.cols == 1 && response.rows == known.rows { Observations::Rows }
                else if response.rows == 1 && response.cols == known.cols { Observations::Columns }
                else { return Err(REF) };
            (layout, columns(known,layout)?)
        } else {
            (Observations::Flat,vec![(1..=response.cells.len()).map(|position|position as f64).collect()])
        };
        let predictors = data.len();
        if predictors > MAX_PREDICTORS { return Err(Fail::Unsupported); }
        let mut values = response.numbers()?;
        let exponential = matches!(name, "LOGEST" | "GROWTH");
        let predicting = matches!(name, "TREND" | "GROWTH");
        let optional_bool = |index: usize, default, remaining: &mut usize| {
            argument(index).map_or(Ok(default), |argument| self.scalar(argument,remaining)?.boolean())
        };
        let intercept = optional_bool(2 + usize::from(predicting),true,remaining)?;
        if exponential {
            for value in &mut values {
                if *value <= 0.0 { return Err(NUM); }
                *value = value.ln();
            }
        }
        self.calc.spend(values.len() * predictors * predictors * 2)?;
        let fit = LinearFit::fit(&values,&data,intercept);
        if !predicting {
            let stats = optional_bool(3,false,remaining)?;
            if stats { self.calc.spend(predictors * predictors * predictors)?; }
            return fit.report(stats,exponential);
        }
        let (shape,new_values) = if let Some(new) = argument(2) {
            let matrix = self.input(new,remaining)?;
            let layout = if predictors == 1 { Observations::Flat } else { layout };
            let shape = match layout {
                Observations::Rows => (matrix.rows,1),
                Observations::Columns => (1,matrix.cols),
                Observations::Flat => (matrix.rows,matrix.cols),
            };
            let values = columns(matrix,layout)?;
            if values.len() != predictors { return Err(REF); }
            (shape,values)
        } else { (original,data) };
        let (rows, cols) = shape;
        self.calc.spend(rows * cols * predictors)?;
        Matrix::new(rows,cols,|row,col| {
            let value = fit.predict(&new_values,row*cols+col);
            finite(if exponential { value.exp() } else { value })
        })
    }
}
