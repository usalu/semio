//! ✖️ Aligned sparse worksheet arrays for SUMPRODUCT.

use super::{binary_value, compare_value, finite, information_result, Area, Calc, Eval, Expr, Fail, Operand, Val, VALUE};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

type Offset = (u32, u32);
type Shape = (u32, u32);

enum ProductTerm<'a> {
    Scalar(Eval<Val>),
    Range(Area),
    Negate(Box<Self>),
    Percent(Box<Self>),
    Binary(char, Box<Self>, Box<Self>),
    Compare(&'a str, Box<Self>, Box<Self>),
    Information(&'a str, Box<Self>),
}

impl ProductTerm<'_> {
    fn evaluate(&self, calc: &Calc<'_>, offset: Option<Offset>) -> Eval<Val> {
        match self {
            Self::Scalar(value) => value.clone(),
            Self::Range(area) => offset.map_or(Ok(Val::Empty), |(row, col)| {
                calc.cell_value(area.first_sheet, area.rows.0 + row, area.cols.0 + col)
            }),
            Self::Negate(argument) => finite(-argument.evaluate(calc, offset)?.number()?),
            Self::Percent(argument) => finite(argument.evaluate(calc, offset)?.number()? / 100.0),
            Self::Binary(operator, left, right) => {
                let left = left.evaluate(calc, offset)?;
                if *operator != '&' { left.number()?; }
                binary_value(*operator, left, right.evaluate(calc, offset)?)
            }
            Self::Compare(operator, left, right) => compare_value(operator, left.evaluate(calc, offset)?, right.evaluate(calc, offset)?),
            Self::Information(name, argument) => information_result(name, argument.evaluate(calc, offset)),
        }
    }
}

fn match_shape(shape: &mut Option<Shape>, candidate: Shape) -> Eval<()> {
    match shape {
        Some(current) if *current != candidate => Err(VALUE),
        Some(_) => Ok(()),
        None => { *shape = Some(candidate); Ok(()) }
    }
}

fn compile_term<'a>(calc: &Calc<'_>, home: usize, expression: &'a Expr, shape: &mut Option<Shape>, inputs: &mut Vec<Area>) -> Eval<ProductTerm<'a>> {
    let mut compile = |expr: &'a Expr| compile_term(calc, home, expr, shape, inputs).map(Box::new);
    Ok(match expression {
        Expr::Neg(argument) => ProductTerm::Negate(compile(argument.as_ref())?),
        Expr::Percent(argument) => ProductTerm::Percent(compile(argument.as_ref())?),
        Expr::Binary(operator, left, right) => ProductTerm::Binary(*operator, compile(left.as_ref())?, compile(right.as_ref())?),
        Expr::Compare(operator, left, right) => ProductTerm::Compare(operator, compile(left.as_ref())?, compile(right.as_ref())?),
        Expr::Call(name, arguments) if matches!(name.as_str(), "ISNUMBER" | "ISTEXT" | "ISNONTEXT" | "ISLOGICAL" | "ISERROR" | "ISERR" | "ISNA") => {
            let [Some(argument)] = arguments.as_slice() else { return Err(VALUE) };
            ProductTerm::Information(name, compile(argument)?)
        }
        Expr::Cell(_) | Expr::Range(..) | Expr::Name(_) | Expr::SheetSpan { .. } => match calc.operand(home, expression) {
            Ok(Operand::Area(area)) => {
                if area.first_sheet != area.last_sheet { return Err(VALUE); }
                let bounds = (area.rows.1 - area.rows.0 + 1, area.cols.1 - area.cols.0 + 1);
                if bounds == (1, 1) {
                    ProductTerm::Scalar(calc.value_of(Operand::Area(area)))
                } else {
                    if calc.area_has_missing_array_cache(area.first_sheet, area.rows, area.cols) { return Err(Fail::Unresolved); }
                    match_shape(shape, bounds)?;
                    inputs.push(area);
                    ProductTerm::Range(area)
                }
            }
            Ok(Operand::Value(value)) => ProductTerm::Scalar(Ok(value)),
            Err(error) => ProductTerm::Scalar(Err(error)),
        },
        expression => ProductTerm::Scalar(calc.scalar(home, expression)),
    })
}

impl Calc<'_> {
    /// 🔢️ Multiplies aligned array entries and folds absent positions as runs.
    pub(super) fn sum_product(&self, home: usize, arguments: &[Option<Expr>]) -> Eval<Val> {
        if !(1..=255).contains(&arguments.len()) { return Err(VALUE); }
        let mut shape = None;
        let mut inputs = Vec::new();
        let mut terms = Vec::with_capacity(arguments.len());
        for argument in arguments {
            let mut argument_shape = None;
            let term = compile_term(self, home, argument.as_ref().ok_or(VALUE)?, &mut argument_shape, &mut inputs)?;
            match_shape(&mut shape, argument_shape.unwrap_or((1, 1)))?;
            terms.push(term);
        }
        let (height, width) = shape.expect("at least one SUMPRODUCT argument");
        let product = |offset| terms.iter().try_fold(1.0, |product, term| -> Eval<f64> {
            let value = match term.evaluate(self, offset)? { Val::Num(value) => value, _ => 0.0 };
            Ok(product * value)
        });
        let mut scans = inputs.iter().map(|area| {
            Self::area_entries(&self.cells[area.first_sheet], area.rows, area.cols)
                .map(move |((row, col), _)| (row - area.rows.0, col - area.cols.0))
        }).collect::<Vec<_>>();
        let mut available = scans.iter_mut().enumerate()
            .filter_map(|(index, scan)| scan.next().map(|offset| Reverse((offset, index))))
            .collect::<BinaryHeap<_>>();
        let mut total = 0.0;
        let mut next = 0;
        let mut blank = None;
        let mut add_gap = |total: &mut f64, count| -> Eval<()> {
            if count > 0 {
                let contribution = match blank { Some(value) => value, None => { let value = product(None)?; blank = Some(value); value } };
                *total += contribution * count as f64;
            }
            Ok(())
        };
        while let Some(Reverse((offset, index))) = available.pop() {
            let position = u64::from(offset.0) * u64::from(width) + u64::from(offset.1);
            if position >= next {
                add_gap(&mut total, position - next)?;
                total += product(Some(offset))?;
                next = position + 1;
            }
            if let Some(offset) = scans[index].next() { available.push(Reverse((offset, index))); }
        }
        add_gap(&mut total, u64::from(height) * u64::from(width) - next)?;
        finite(total)
    }
}
