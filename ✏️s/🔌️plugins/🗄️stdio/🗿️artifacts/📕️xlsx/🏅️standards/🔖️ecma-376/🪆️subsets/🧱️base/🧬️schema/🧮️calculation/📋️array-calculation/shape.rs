//! 📐️ Evaluates bounded worksheet operations whose results have their own rectangular shape.

use super::{expression, finite, Calc, Eval, Expr, Fail, Val, Vector, XlsxArrayFormulaRange, MAX_ARRAY_FORMULA_CELLS, NA, NUM, VALUE};
use std::ops::Range;

#[path = "✂️text-split/🦀️.rs"]
mod text_split;
#[path = "regression.rs"]
mod regression;

const EMPTY_ARRAY: Fail = Fail::Excel("#CALC!");

#[path = "groupby.rs"]
mod groupby;
#[path = "pivotby.rs"]
mod pivotby;

pub(super) fn supported(name: &str) -> bool {
    matches!(name, "ANCHORARRAY" | "GROUPBY" | "PIVOTBY" | "LINEST" | "LOGEST" | "TREND" | "GROWTH" | "FREQUENCY" | "MODE.MULT" | "MAKEARRAY" | "MAP" | "BYROW" | "BYCOL" | "SCAN" | "SORTBY" | "TRIMRANGE" | "TEXTSPLIT" | "CHOOSECOLS" | "CHOOSEROWS" | "TOCOL" | "TOROW" | "WRAPROWS" | "WRAPCOLS" | "EXPAND" | "MINVERSE" | "MMULT" | "MUNIT" | "SEQUENCE" | "TRANSPOSE" | "TAKE" | "DROP" | "HSTACK" | "VSTACK" | "FILTER" | "SORT" | "UNIQUE")
}

pub(super) struct Matrix {
    rows: usize,
    cols: usize,
    cells: Vec<Eval<Val>>,
}

impl Matrix {
    fn new(rows: usize, cols: usize, mut cell: impl FnMut(usize, usize) -> Eval<Val>) -> Eval<Self> {
        Self::check_size(rows, cols)?;
        let mut cells = Vec::with_capacity(rows * cols);
        for row in 0..rows {
            for col in 0..cols {
                cells.push(cell(row, col));
            }
        }
        Ok(Self { rows, cols, cells })
    }

    fn check_size(rows: usize, cols: usize) -> Eval<()> {
        if rows == 0 || cols == 0 {
            return Err(EMPTY_ARRAY);
        }
        if rows.saturating_mul(cols) > MAX_ARRAY_FORMULA_CELLS {
            return Err(Fail::Unsupported);
        }
        Ok(())
    }

    fn at(&self, row: usize, col: usize) -> Eval<Val> {
        self.cells[row * self.cols + col].clone()
    }

    fn numbers(&self) -> Eval<Vec<f64>> {
        self.cells.iter().map(|value| match value {
            Ok(Val::Num(number)) if number.is_finite() => Ok(*number),
            Ok(_) => Err(VALUE),
            Err(error) => Err(error.clone()),
        }).collect()
    }

    pub(super) fn into_parts(self) -> (usize, usize, Vec<Eval<Val>>) { (self.rows, self.cols, self.cells) }

    pub(super) fn fit(self, rows: u32, cols: u32) -> Option<Vec<Eval<Val>>> {
        (self.rows == rows as usize && self.cols == cols as usize).then_some(self.cells)
    }
}

pub(super) struct ShapeContext<'a, 'book> {
    pub(super) calc: &'a Calc<'book>,
    pub(super) home: usize,
    pub(super) target: &'a XlsxArrayFormulaRange,
    pub(super) rows: u32,
    pub(super) cols: u32,
}

impl ShapeContext<'_, '_> {
    pub(super) fn evaluate(&self, name: &str, arguments: &[Option<Expr>], remaining: &mut usize) -> Eval<Matrix> {
        let argument = |index: usize| arguments.get(index).and_then(Option::as_ref);
        match (name, arguments.len()) {
            ("GROUPBY", 3..=8) => self.groupby(arguments, remaining),
            ("PIVOTBY", 8..=11) => self.pivotby(arguments, remaining),
            ("ANCHORARRAY", 1) => self.area_matrix(self.calc.dynamic_reference(self.home, name, arguments)?, remaining),
            ("LINEST" | "LOGEST" | "TREND" | "GROWTH", 1..=4) => self.regression(name, arguments, remaining),
            ("MODE.MULT", 1..=254) => {
                let modes = self.calc.modes(self.home, arguments)?;
                Matrix::new(modes.len(), 1, |row, _| Ok(Val::Num(modes[row])))
            }
            ("FREQUENCY", 2) => self.frequencies(
                argument(0).ok_or(VALUE)?, argument(1).ok_or(VALUE)?, remaining,
            ),
            ("MAKEARRAY", 3) => {
                let rows = self.number(argument(0), 0.0, remaining)?.trunc();
                let cols = self.number(argument(1), 0.0, remaining)?.trunc();
                if !rows.is_finite() || !cols.is_finite() || rows < 1.0 || cols < 1.0 { return Err(VALUE); }
                if rows > MAX_ARRAY_FORMULA_CELLS as f64 || cols > MAX_ARRAY_FORMULA_CELLS as f64 { return Err(Fail::Unsupported); }
                let (rows, cols) = (rows as usize, cols as usize);
                Matrix::check_size(rows, cols)?;
                let lambda = argument(2).ok_or(VALUE)?;
                self.calc.lambda_arity(lambda, 2)?;
                self.calc.spend(rows * cols)?;
                Matrix::new(rows, cols, |row, col| self.calc.lambda_invoke(self.home, lambda, &[Some(Expr::Num((row + 1) as f64)), Some(Expr::Num((col + 1) as f64))]))
            }
            ("MAP", 2..=254) => {
                let lambda = arguments.last().and_then(Option::as_ref).ok_or(VALUE)?;
                self.calc.lambda_arity(lambda, arguments.len() - 1)?;
                let mut sources = Vec::new();
                for argument in &arguments[..arguments.len()-1] { sources.push(self.input(argument.as_ref().ok_or(VALUE)?, remaining)?); }
                let (rows, cols) = (sources[0].rows, sources[0].cols);
                if sources.iter().any(|source| (source.rows, source.cols) != (rows, cols)) { return Err(Fail::Unsupported); }
                self.calc.spend(rows.saturating_mul(cols).saturating_mul(sources.len()))?;
                Matrix::new(rows, cols, |row, col| {
                    let args = sources.iter().map(|source| value_expression(source.at(row, col)).map(Some)).collect::<Eval<Vec<_>>>()?;
                    self.calc.lambda_invoke(self.home, lambda, &args)
                })
            }
            ("BYROW" | "BYCOL", 2) => {
                let source = self.input(argument(0).ok_or(VALUE)?, remaining)?;
                let lambda = argument(1).ok_or(VALUE)?;
                self.calc.lambda_arity(lambda, 1)?;
                let vertical = name == "BYROW";
                let (rows, cols) = if vertical { (source.rows, 1) } else { (1, source.cols) };
                self.calc.spend(source.rows.saturating_mul(source.cols))?;
                Matrix::new(rows, cols, |row, col| {
                    let (height, width) = if vertical { (1, source.cols) } else { (source.rows, 1) };
                    let mut values = Vec::with_capacity(height * width);
                    for i in 0..height { for j in 0..width { values.push(value_literal(source.at(if vertical { row } else { i }, if vertical { j } else { col }))?); } }
                    let slice = Expr::Array { rows: height, cols: width, values };
                    self.calc.lambda_invoke(self.home, lambda, &[Some(slice)])
                })
            }
            ("SCAN", 3) => {
                let (rows, cols, values) = self.lambda_fold(arguments, remaining, true)?;
                Matrix::new(rows, cols, |row, col| values[row * cols + col].clone())
            }
            ("SORTBY", 2..=255) => {
                let source = self.input(argument(0).ok_or(VALUE)?, remaining)?;
                let mut keys = Vec::new();
                let mut vertical = None;
                let mut index = 1;
                while index < arguments.len() {
                    let key = self.input(argument(index).ok_or(VALUE)?, remaining)?;
                    let axis = if key.cols == 1 && key.rows == source.rows { true } else if key.rows == 1 && key.cols == source.cols { false } else { return Err(VALUE); };
                    if vertical.is_some_and(|existing| existing != axis) { return Err(VALUE); }
                    vertical = Some(axis);
                    if key.cells.iter().any(|value| matches!(value, Err(Fail::Unresolved | Fail::Unsupported))) { return Err(Fail::Unsupported); }
                    let order = self.number(argument(index + 1), 1.0, remaining)?.trunc();
                    if order != 1.0 && order != -1.0 { return Err(VALUE); }
                    keys.push((key.cells, order < 0.0));
                    index += 2;
                }
                let vertical = vertical.ok_or(VALUE)?;
                let length = if vertical { source.rows } else { source.cols };
                self.calc.spend(length.saturating_mul(keys.len()).saturating_mul((usize::BITS - length.leading_zeros()) as usize))?;
                let mut positions: Vec<_> = (0..length).collect();
                positions.sort_by(|left, right| keys.iter().map(|(key, descending)| sort_order(&key[*left], &key[*right], *descending)).find(|ordering| !ordering.is_eq()).unwrap_or(std::cmp::Ordering::Equal));
                Matrix::new(source.rows, source.cols, |row, col| if vertical { source.at(positions[row], col) } else { source.at(row, positions[col]) })
            }
            ("TRIMRANGE", 1..=3) => {
                let source = self.input(argument(0).ok_or(VALUE)?, remaining)?;
                let rows = self.number(argument(1), 3.0, remaining)?.trunc();
                let cols = self.number(argument(2), 3.0, remaining)?.trunc();
                if !(0.0..=3.0).contains(&rows) || !(0.0..=3.0).contains(&cols) { return Err(VALUE); }
                if source.cells.iter().any(|value| matches!(value, Err(Fail::Unresolved | Fail::Unsupported))) { return Err(Fail::Unsupported); }
                let row_nonempty = |row| (0..source.cols).any(|col| !matches!(source.cells[row * source.cols + col], Ok(Val::Empty)));
                let col_nonempty = |col| (0..source.rows).any(|row| !matches!(source.cells[row * source.cols + col], Ok(Val::Empty)));
                let (mut first_row, mut last_row, mut first_col, mut last_col) = (0, source.rows, 0, source.cols);
                if rows as u8 & 1 != 0 { while first_row < last_row && !row_nonempty(first_row) { first_row += 1; } }
                if rows as u8 & 2 != 0 { while first_row < last_row && !row_nonempty(last_row - 1) { last_row -= 1; } }
                if cols as u8 & 1 != 0 { while first_col < last_col && !col_nonempty(first_col) { first_col += 1; } }
                if cols as u8 & 2 != 0 { while first_col < last_col && !col_nonempty(last_col - 1) { last_col -= 1; } }
                Matrix::new(last_row - first_row, last_col - first_col, |row, col| source.at(first_row + row, first_col + col))
            }
            ("TEXTSPLIT", 2..=6) => {
                let text = self.scalar(argument(0).ok_or(VALUE)?, remaining)?.text();
                let columns = self.delimiters(argument(1), remaining)?;
                let rows = self.delimiters(argument(2), remaining)?;
                if columns.is_empty() && rows.is_empty() { return Err(VALUE); }
                let ignore_empty = if let Some(value) = argument(3) { self.scalar(value, remaining)?.boolean()? } else { false };
                let mode = self.number(argument(4), 0.0, remaining)?.trunc();
                if mode != 0.0 && mode != 1.0 { return Err(VALUE); }
                let padding = argument(5).map_or(Err(NA), |value| self.scalar(value, remaining));
                if let Err(error @ (Fail::Unresolved | Fail::Unsupported)) = &padding { return Err(error.clone()); }
                let pieces = text_split::split_text(self.calc, &text, &columns, &rows, ignore_empty, mode == 1.0)?;
                let width = pieces.iter().map(Vec::len).max().unwrap_or(0);
                Matrix::new(pieces.len(), width, |row, col| pieces[row].get(col).map_or_else(|| padding.clone(), |value| Ok(Val::Text(value.clone()))))
            }
            ("CHOOSECOLS" | "CHOOSEROWS", 2..=255) => {
                let source = self.input(argument(0).ok_or(VALUE)?, remaining)?;
                let vertical = name == "CHOOSEROWS";
                let length = if vertical { source.rows } else { source.cols };
                let mut selected = Vec::new();
                for argument in &arguments[1..] {
                    let indices = self.input(argument.as_ref().ok_or(VALUE)?, remaining)?;
                    for value in indices.cells {
                        let number = value?.number()?.trunc();
                        if !number.is_finite() || number == 0.0 || number.abs() > length as f64 { return Err(VALUE); }
                        let breadth = if vertical { source.cols } else { source.rows };
                        if selected.len() >= MAX_ARRAY_FORMULA_CELLS / breadth { return Err(Fail::Unsupported); }
                        selected.push(if number > 0.0 { number as usize - 1 } else { length - (-number) as usize });
                    }
                }
                let (rows, cols) = if vertical { (selected.len(), source.cols) } else { (source.rows, selected.len()) };
                Matrix::new(rows, cols, |row, col| if vertical { source.at(selected[row], col) } else { source.at(row, selected[col]) })
            }
            ("TOCOL" | "TOROW", 1..=3) => {
                let source = self.input(argument(0).ok_or(VALUE)?, remaining)?;
                let ignore = self.number(argument(1), 0.0, remaining)?.trunc();
                if !(0.0..=3.0).contains(&ignore) { return Err(VALUE); }
                let by_column = if let Some(value) = argument(2) { self.scalar(value, remaining)?.boolean()? } else { false };
                let mut selected = Vec::new();
                for position in 0..source.rows * source.cols {
                    let (row, col) = if by_column { (position % source.rows, position / source.rows) } else { (position / source.cols, position % source.cols) };
                    let value = source.at(row, col);
                    match &value {
                        Err(error @ (Fail::Unresolved | Fail::Unsupported)) => return Err(error.clone()),
                        Err(Fail::Excel(_)) if ignore as u8 & 2 != 0 => continue,
                        Ok(Val::Empty) if ignore as u8 & 1 != 0 => continue,
                        _ => selected.push(value),
                    }
                }
                let (rows, cols) = if name == "TOCOL" { (selected.len(), 1) } else { (1, selected.len()) };
                Matrix::new(rows, cols, |row, col| selected[row * cols + col].clone())
            }
            ("WRAPROWS" | "WRAPCOLS", 2 | 3) => {
                let source = self.input(argument(0).ok_or(VALUE)?, remaining)?;
                if source.rows != 1 && source.cols != 1 { return Err(VALUE); }
                let count = self.number(argument(1), 0.0, remaining)?.trunc();
                if !count.is_finite() || count < 1.0 { return Err(NUM); }
                let length = source.rows * source.cols;
                if count > MAX_ARRAY_FORMULA_CELLS as f64 { return Err(Fail::Unsupported); }
                let count = count as usize;
                let other = length.div_ceil(count);
                let (rows, cols) = if name == "WRAPROWS" { (other, count) } else { (count, other) };
                let padding = argument(2).map_or(Err(NA), |value| self.scalar(value, remaining));
                if let Err(error @ (Fail::Unresolved | Fail::Unsupported)) = &padding { return Err(error.clone()); }
                Matrix::new(rows, cols, |row, col| {
                    let index = if name == "WRAPROWS" { row * count + col } else { col * count + row };
                    source.cells.get(index).cloned().unwrap_or_else(|| padding.clone())
                })
            }
            ("EXPAND", 1..=4) => {
                let source = self.input(argument(0).ok_or(VALUE)?, remaining)?;
                let rows = self.number(argument(1), source.rows as f64, remaining)?.trunc();
                let cols = self.number(argument(2), source.cols as f64, remaining)?.trunc();
                if !rows.is_finite() || !cols.is_finite() || rows < source.rows as f64 || cols < source.cols as f64 { return Err(VALUE); }
                if rows > usize::MAX as f64 || cols > usize::MAX as f64 { return Err(Fail::Unsupported); }
                let (rows, cols) = (rows as usize, cols as usize);
                let padding = argument(3).map_or(Err(NA), |value| self.scalar(value, remaining));
                if let Err(error @ (Fail::Unresolved | Fail::Unsupported)) = &padding { return Err(error.clone()); }
                Matrix::new(rows, cols, |row, col| if row < source.rows && col < source.cols { source.at(row, col) } else { padding.clone() })
            }
            ("MUNIT", 1) => {
                let size = self.number(argument(0), 0.0, remaining)?.trunc();
                if !size.is_finite() || size < 1.0 { return Err(VALUE); }
                if size > 64.0 { return Err(Fail::Unsupported); }
                let size = size as usize;
                self.calc.spend(size * size)?;
                Matrix::new(size, size, |row, col| Ok(Val::Num(if row == col { 1.0 } else { 0.0 })))
            }
            ("MINVERSE", 1) => {
                let source = self.input(argument(0).ok_or(VALUE)?, remaining)?;
                if source.rows != source.cols { return Err(VALUE); }
                let values = source.numbers()?;
                let (_, inverse) = super::super::matrix::eliminate(self.calc, values, source.rows, true)?;
                Matrix::new(source.rows, source.cols, |row, col| Ok(Val::Num(inverse[row * source.cols + col])))
            }
            ("MMULT", 2) => {
                let left = self.input(argument(0).ok_or(VALUE)?, remaining)?;
                let right = self.input(argument(1).ok_or(VALUE)?, remaining)?;
                if left.cols != right.rows { return Err(VALUE); }
                Matrix::check_size(left.rows, right.cols)?;
                let values = super::super::matrix::multiply(self.calc, &left.numbers()?, &right.numbers()?, left.rows, left.cols, right.cols)?;
                Matrix::new(left.rows, right.cols, |row, col| Ok(Val::Num(values[row * right.cols + col])))
            }
            ("SEQUENCE", 1..=4) => {
                let rows = self.number(argument(0), 1.0, remaining)?.trunc();
                let cols = self.number(argument(1), 1.0, remaining)?.trunc();
                let start = self.number(argument(2), 1.0, remaining)?;
                let step = self.number(argument(3), 1.0, remaining)?;
                if rows < 0.0 || cols < 0.0 {
                    return Err(NUM);
                }
                let cols = cols as usize;
                Matrix::new(rows as usize, cols, |row, col| {
                    let index = row * cols + col;
                    finite((index as f64).mul_add(step, start))
                })
            }
            ("FILTER", 2 | 3) => {
                let source = self.input(argument(0).ok_or(VALUE)?, remaining)?;
                let include = self.input(argument(1).ok_or(VALUE)?, remaining)?;
                let vertical = include.rows == source.rows && include.cols == 1;
                let horizontal = include.rows == 1 && include.cols == source.cols;
                if !vertical && !horizontal { return Err(VALUE); }
                let length = if vertical { source.rows } else { source.cols };
                let mut selected = Vec::new();
                for index in 0..length {
                    let value = if vertical { include.at(index, 0) } else { include.at(0, index) }?;
                    if value.boolean()? { selected.push(index); }
                }
                if selected.is_empty() {
                    return argument(2).map_or(Err(EMPTY_ARRAY), |fallback| self.input(fallback, remaining));
                }
                let (rows, cols) = if vertical { (selected.len(), source.cols) } else { (source.rows, selected.len()) };
                Matrix::new(rows, cols, |row, col| if vertical { source.at(selected[row], col) } else { source.at(row, selected[col]) })
            }
            ("SORT", 1..=4) => {
                let source = self.input(argument(0).ok_or(VALUE)?, remaining)?;
                let index = self.number(argument(1), 1.0, remaining)?.trunc();
                let order = self.number(argument(2), 1.0, remaining)?.trunc();
                let by_column = if let Some(value) = argument(3) { self.scalar(value, remaining)?.boolean()? } else { false };
                let width = if by_column { source.rows } else { source.cols };
                if index < 1.0 || index > width as f64 || (order != 1.0 && order != -1.0) { return Err(VALUE); }
                let index = index as usize - 1;
                let length = if by_column { source.cols } else { source.rows };
                let mut keys = Vec::with_capacity(length);
                for item in 0..length {
                    let value = if by_column { source.at(index, item) } else { source.at(item, index) };
                    if matches!(value, Err(Fail::Unresolved | Fail::Unsupported)) { return Err(Fail::Unsupported); }
                    keys.push(value);
                }
                let mut positions: Vec<_> = (0..length).collect();
                positions.sort_by(|left, right| sort_order(&keys[*left], &keys[*right], order < 0.0));
                Matrix::new(source.rows, source.cols, |row, col| if by_column { source.at(row, positions[col]) } else { source.at(positions[row], col) })
            }
            ("UNIQUE", 1..=3) => {
                let source = self.input(argument(0).ok_or(VALUE)?, remaining)?;
                let by_column = if let Some(value) = argument(1) { self.scalar(value, remaining)?.boolean()? } else { false };
                let exactly_once = if let Some(value) = argument(2) { self.scalar(value, remaining)?.boolean()? } else { false };
                if source.cells.iter().any(|value| matches!(value, Err(Fail::Unresolved | Fail::Unsupported))) { return Err(Fail::Unsupported); }
                let length = if by_column { source.cols } else { source.rows };
                let breadth = if by_column { source.rows } else { source.cols };
                let equal = |a, b| (0..breadth).all(|i| {
                    let left = if by_column { source.at(i, a) } else { source.at(a, i) };
                    let right = if by_column { source.at(i, b) } else { source.at(b, i) };
                    match (left, right) { (Ok(a), Ok(b)) => super::super::compare(&a, &b) == std::cmp::Ordering::Equal, (Err(a), Err(b)) => a == b, _ => false }
                });
                let mut selected = Vec::new();
                for item in 0..length {
                    if (0..item).any(|previous| equal(item, previous)) { continue; }
                    if exactly_once && (item + 1..length).any(|other| equal(item, other)) { continue; }
                    selected.push(item);
                }
                let (rows, cols) = if by_column { (source.rows, selected.len()) } else { (selected.len(), source.cols) };
                Matrix::new(rows, cols, |row, col| if by_column { source.at(row, selected[col]) } else { source.at(selected[row], col) })
            }
            ("TRANSPOSE", 1) => {
                let source = self.input(argument(0).ok_or(VALUE)?, remaining)?;
                Matrix::new(source.cols, source.rows, |row, col| source.at(col, row))
            }
            ("TAKE" | "DROP", 2 | 3) => {
                let source = self.input(argument(0).ok_or(VALUE)?, remaining)?;
                let extent = |index, length, remaining: &mut usize| {
                    if let Some(value) = argument(index) {
                        let amount = self.number(Some(value), 0.0, remaining)?.trunc() as i32;
                        window(name, length, amount)
                    } else {
                        Ok(0..length)
                    }
                };
                let rows = extent(1, source.rows, remaining)?;
                let cols = extent(2, source.cols, remaining)?;
                Matrix::new(rows.len(), cols.len(), |row, col| source.at(rows.start + row, cols.start + col))
            }
            ("HSTACK" | "VSTACK", 1..=255) => {
                let horizontal = name == "HSTACK";
                let mut pieces = Vec::new();
                let mut length = 0;
                let mut width = 0;
                for argument in arguments {
                    let piece = self.input(argument.as_ref().ok_or(VALUE)?, remaining)?;
                    let (piece_length, piece_width) = if horizontal { (piece.cols, piece.rows) } else { (piece.rows, piece.cols) };
                    length += piece_length;
                    width = width.max(piece_width);
                    Matrix::check_size(length, width)?;
                    pieces.push((length, piece));
                }
                let (rows, cols) = if horizontal { (width, length) } else { (length, width) };
                Matrix::new(rows, cols, |row, col| {
                    let position = if horizontal { col } else { row };
                    let selected = pieces.partition_point(|(end, _)| *end <= position);
                    let start = selected.checked_sub(1).map_or(0, |previous| pieces[previous].0);
                    let piece = &pieces[selected].1;
                    let (row, col) = if horizontal { (row, col - start) } else { (row - start, col) };
                    if row < piece.rows && col < piece.cols {
                        piece.at(row, col)
                    } else {
                        Err(NA)
                    }
                })
            }
            _ => Err(VALUE),
        }
    }

    pub(super) fn reduce(&self, arguments: &[Option<Expr>], remaining: &mut usize) -> Eval<Val> {
        let (_, _, values) = self.lambda_fold(arguments, remaining, false)?;
        values.into_iter().last().ok_or(VALUE)?
    }

    fn lambda_fold(&self, arguments: &[Option<Expr>], remaining: &mut usize, scan: bool) -> Eval<(usize, usize, Vec<Eval<Val>>)> {
        let [initial, Some(source), Some(lambda)] = arguments else { return Err(VALUE) };
        self.calc.lambda_arity(lambda, 2)?;
        let source = self.input(source, remaining)?;
        self.calc.spend(source.cells.len())?;
        let mut position = 0;
        let mut accumulator = if let Some(initial) = initial { self.scalar(initial, remaining) } else if scan { Ok(Val::Num(0.0)) } else { position = 1; source.cells[0].clone() };
        let mut values = Vec::with_capacity(if scan { source.cells.len() } else { 1 });
        while position < source.cells.len() {
            let args = [Some(value_expression(accumulator)?), Some(value_expression(source.cells[position].clone())?)];
            accumulator = self.calc.lambda_invoke(self.home, lambda, &args);
            if scan { values.push(accumulator.clone()); }
            position += 1;
        }
        if !scan { values.push(accumulator); }
        Ok((source.rows, source.cols, values))
    }

    fn frequencies(&self, data: &Expr, bins: &Expr, remaining: &mut usize) -> Eval<Matrix> {
        let data = self.input(data, remaining)?;
        let bins = self.input(bins, remaining)?;
        let mut sorted = Vec::new();
        for entry in bins.cells {
            if let Val::Num(value) = entry? {
                sorted.push((value, sorted.len()));
            }
        }
        let count = sorted.len() + 1;
        Matrix::check_size(count, 1)?;
        let search_cost = count.ilog2() as usize + 1;
        self.calc.spend((data.cells.len() + sorted.len()) * search_cost)?;
        sorted.sort_unstable_by(|(left, i), (right, j)| left.partial_cmp(right).unwrap_or(std::cmp::Ordering::Equal).then(i.cmp(j)));
        let mut frequencies = vec![0u32; count];
        for entry in data.cells {
            if let Val::Num(value) = entry? {
                let position = sorted.partition_point(|(limit, _)| *limit < value);
                let bin = sorted.get(position).map_or(count - 1, |(_, original)| *original);
                frequencies[bin] += 1;
            }
        }
        Matrix::new(count, 1, |row, _| Ok(Val::Num(f64::from(frequencies[row]))))
    }

    pub(super) fn determinant(&self, arguments: &[Option<Expr>], remaining: &mut usize) -> Eval<Val> {
        let [Some(argument)] = arguments else { return Err(VALUE) };
        let source = self.input(argument, remaining)?;
        if source.rows != source.cols { return Err(VALUE); }
        let (determinant, _) = super::super::matrix::eliminate(self.calc, source.numbers()?, source.rows, false)?;
        finite(determinant)
    }

    fn delimiters(&self, argument: Option<&Expr>, remaining: &mut usize) -> Eval<Vec<String>> {
        let Some(argument) = argument else { return Ok(Vec::new()); };
        self.input(argument, remaining)?.cells.into_iter().map(|value| {
            let text = value?.text();
            if text.is_empty() { Err(VALUE) } else { Ok(text) }
        }).collect()
    }

    fn number(&self, argument: Option<&Expr>, default: f64, remaining: &mut usize) -> Eval<f64> {
        let Some(argument) = argument else {
            return Ok(default);
        };
        self.scalar(argument, remaining)?.number()
    }

    fn scalar(&self, argument: &Expr, remaining: &mut usize) -> Eval<Val> {
        match expression(self.calc, self.home, self.target, self.rows, self.cols, argument, remaining) {
            Some(Vector::Scalar(value)) => value,
            Some(Vector::Grid(_)) => Err(Fail::Unsupported),
            None if *remaining == 0 => Err(Fail::Unsupported),
            None => {
                let footprint = super::SpillFootprint {
                    calc: self.calc,
                    home: self.home,
                    rows: (self.target.first_row, self.target.last_row),
                    cols: (self.target.first_col, self.target.last_col),
                };
                if footprint.overlaps(argument, 0, &mut Vec::new()) { return Err(Fail::Unresolved); }
                self.calc.scalar(self.home, argument)
            }
        }
    }

    pub(super) fn input(&self, argument: &Expr, remaining: &mut usize) -> Eval<Matrix> {
        *remaining = remaining.checked_sub(1).ok_or(Fail::Unsupported)?;
        match argument {
            Expr::Array { rows, cols, values } => {
                if rows.checked_mul(*cols) != Some(values.len()) { return Err(Fail::Unsupported); }
                self.calc.spend(values.len())?;
                Matrix::new(*rows, *cols, |row, col| super::literal_value(&values[row * *cols + col]))
            }
            Expr::Call(name, arguments) if supported(name) => {
                *remaining = remaining.checked_sub(1).ok_or(Fail::Unsupported)?;
                self.evaluate(name, arguments, remaining)
            }
            Expr::Binary(operator, left, right) => {
                let left = self.input(left, remaining)?;
                let right = self.input(right, remaining)?;
                broadcast(&left, &right, |a, b| { let a = a?; if *operator != '&' { a.number()?; } super::super::binary_value(*operator, a, b?) })
            }
            Expr::Compare(operator, left, right) => {
                let left = self.input(left, remaining)?;
                let right = self.input(right, remaining)?;
                broadcast(&left, &right, |a, b| super::super::compare_value(operator, a?, b?))
            }
            Expr::Neg(inner) | Expr::Percent(inner) => {
                let value = self.input(inner, remaining)?;
                Matrix::new(value.rows, value.cols, |row, col| {
                    let number = value.at(row, col)?.number()?;
                    finite(if matches!(argument, Expr::Neg(_)) { -number } else { number / 100.0 })
                })
            }
            Expr::Cell(_) | Expr::Range(..) => self.area_matrix(self.calc.reference_area(self.home, argument)?, remaining),
            Expr::Call(name, _) if matches!(name.as_str(), "OFFSET" | "INDIRECT" | "ANCHORARRAY") => self.area_matrix(self.calc.reference_area(self.home, argument)?, remaining),
            Expr::Name(_) => match self.calc.operand(self.home, argument)? {
                super::super::Operand::Area(area) => self.area_matrix(area, remaining),
                super::super::Operand::Value(value) => Matrix::new(1, 1, |_, _| Ok(value.clone())),
            },
            _ => {
                let value = self.scalar(argument, remaining);
                Matrix::new(1, 1, |_, _| value.clone())
            }
        }
    }

    fn area_matrix(&self, area: super::super::Area, remaining: &mut usize) -> Eval<Matrix> {
        *remaining = remaining.checked_sub(1).ok_or(Fail::Unsupported)?;
        if area.first_sheet != area.last_sheet { return Err(Fail::Unsupported); }
        let sheet = area.first_sheet;
        let (first_row, last_row) = area.rows;
        let (first_col, last_col) = area.cols;
        if self.calc.workbook.sheets[sheet].name == self.target.sheet && first_row <= self.target.last_row &&
            self.target.first_row <= last_row && first_col <= self.target.last_col && self.target.first_col <= last_col {
            return Err(Fail::Unresolved);
        }
        Matrix::new((last_row - first_row + 1) as usize, (last_col - first_col + 1) as usize, |row, col| {
            self.calc.cell_value(sheet, first_row + row as u32, first_col + col as u32)
        })
    }
}

fn value_expression(value: Eval<Val>) -> Eval<Expr> {
    match value {
        Ok(Val::Num(value)) => Ok(Expr::Num(value)),
        Ok(Val::Text(value)) => Ok(Expr::Str(value)),
        Ok(Val::Bool(value)) => Ok(Expr::Bool(value)),
        Ok(Val::Empty) => Ok(Expr::Num(0.0)),
        Err(Fail::Excel(error)) => Ok(Expr::Error(error)),
        Err(error) => Err(error),
    }
}

fn value_literal(value: Eval<Val>) -> Eval<super::super::ArrayLiteral> {
    use super::super::ArrayLiteral;
    match value {
        Ok(Val::Num(value)) => Ok(ArrayLiteral::Number(value)),
        Ok(Val::Text(value)) => Ok(ArrayLiteral::Text(value)),
        Ok(Val::Bool(value)) => Ok(ArrayLiteral::Boolean(value)),
        Ok(Val::Empty) => Err(Fail::Unsupported),
        Err(Fail::Excel(error)) => Ok(ArrayLiteral::Error(error)),
        Err(error) => Err(error),
    }
}

fn window(name: &str, length: usize, amount: i32) -> Eval<Range<usize>> {
    if amount == 0 {
        return Err(EMPTY_ARRAY);
    }
    let count = (amount.unsigned_abs() as usize).min(length);
    Ok(match (name, amount > 0) {
        ("TAKE", true) => 0..count,
        ("TAKE", false) => length - count..length,
        ("DROP", true) => count..length,
        _ => 0..length - count,
    })
}

fn broadcast(left: &Matrix, right: &Matrix, apply: impl Fn(Eval<Val>, Eval<Val>) -> Eval<Val>) -> Eval<Matrix> {
    if left.rows != right.rows && left.rows != 1 && right.rows != 1 { return Err(VALUE); }
    if left.cols != right.cols && left.cols != 1 && right.cols != 1 { return Err(VALUE); }
    Matrix::new(left.rows.max(right.rows), left.cols.max(right.cols), |row, col| {
        apply(left.at(if left.rows == 1 { 0 } else { row }, if left.cols == 1 { 0 } else { col }), right.at(if right.rows == 1 { 0 } else { row }, if right.cols == 1 { 0 } else { col }))
    })
}

fn sort_order(left: &Eval<Val>, right: &Eval<Val>, descending: bool) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    match (left, right) {
        (Ok(Val::Empty), Ok(Val::Empty)) => Ordering::Equal,
        (Ok(Val::Empty), _) => Ordering::Greater,
        (_, Ok(Val::Empty)) => Ordering::Less,
        _ => {
            let order = match (left, right) {
                (Ok(a), Ok(b)) => super::super::compare(a, b),
                (Ok(_), Err(_)) => Ordering::Less,
                (Err(_), Ok(_)) => Ordering::Greater,
                (Err(_), Err(_)) => Ordering::Equal,
            };
            if descending { order.reverse() } else { order }
        }
    }
}
