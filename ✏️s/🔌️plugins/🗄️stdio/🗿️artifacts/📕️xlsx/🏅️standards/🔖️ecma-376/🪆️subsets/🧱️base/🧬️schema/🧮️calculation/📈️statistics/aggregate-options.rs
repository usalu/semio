//! 🧮 Evaluates bounded AGGREGATE operations with explicit error options.

use super::{finite, moments, Calc, Eval, Expr, Operand, Val, DIV0, VALUE};
use super::super::{literal_value, Fail};

impl Calc<'_> {
    pub(in super::super) fn aggregate_options(&self, home: usize, arguments: &[Option<Expr>]) -> Eval<Val> {
        if arguments.len() < 3 || arguments.len() > 255 { return Err(VALUE); }
        let operation = self.argument(home, arguments, 0)?.number()?;
        let option = self.argument(home, arguments, 1)?.number()?;
        if !matches!(option, 4.0 | 6.0) || !matches!(operation, 1.0 | 2.0 | 3.0 | 4.0 | 5.0 | 6.0 | 7.0 | 8.0 | 9.0 | 10.0 | 11.0 | 12.0) { return Err(Fail::Unsupported); }
        let mut numbers = Vec::new();
        let mut scanned = 0usize;
        let mut populated = 0usize;
        let mut add = |value: Eval<Val>, direct: bool| -> Eval<()> {
            self.spend(1)?;
            scanned += 1; if scanned > 100_000 { return Err(Fail::Unsupported); }
            let value = match value {
                Ok(value) => value,
                Err(Fail::Excel(_)) if matches!(operation, 4.0 | 5.0) && option == 6.0 && direct => return Err(Fail::Unsupported),
                Err(Fail::Excel(_)) if option == 6.0 || operation == 2.0 => return Ok(()),
                Err(Fail::Excel(_)) if operation == 3.0 => { populated += 1; return Ok(()); },
                Err(error) => return Err(error),
            };
            if !matches!(value, Val::Empty) { populated += 1; }
            let number = match value {
                Val::Num(value) => Some(value),
                Val::Bool(_) | Val::Text(_) if direct => return Err(Fail::Unsupported),
                Val::Empty if direct => Some(0.0),
                _ => None,
            };
            if let Some(number) = number { if numbers.len() >= 100_000 { return Err(Fail::Unsupported); } numbers.push(number); }
            Ok(())
        };
        for argument in &arguments[2..] {
            let Some(expression) = argument else { add(Ok(Val::Empty), true)?; continue; };
            if let Expr::Array { values, .. } = expression {
                for value in values { add(literal_value(value), false)?; }
                continue;
            }
            match self.operand(home, expression) {
                Ok(Operand::Value(value)) => add(Ok(value), true)?,
                Ok(Operand::Area(area)) => for value in self.area_values(area) { add(value, false)?; },
                Err(error) => add(Err(error), true)?,
            }
        }
        drop(add);
        match operation as u8 {
            1 => { if numbers.is_empty() { return Err(DIV0); } finite(numbers.iter().map(|value| value / numbers.len() as f64).sum()) },
            2 => finite(numbers.len() as f64),
            3 => finite(populated as f64),
            4 => finite(numbers.iter().copied().reduce(f64::max).unwrap_or(0.0)),
            5 => finite(numbers.iter().copied().reduce(f64::min).unwrap_or(0.0)),
            6 => finite(if numbers.is_empty() { 0.0 } else { numbers.iter().product() }),
            7 => moments("STDEV.S", &numbers),
            8 => moments("STDEV.P", &numbers),
            9 => finite(numbers.iter().sum()),
            10 => moments("VAR.S", &numbers),
            11 => moments("VAR.P", &numbers),
            12 => { if numbers.is_empty() { return Err(DIV0); } self.spend(numbers.len().saturating_mul(20))?; numbers.sort_unstable_by(f64::total_cmp); let middle = numbers.len() / 2; finite(if numbers.len() % 2 == 0 { numbers[middle - 1] / 2.0 + numbers[middle] / 2.0 } else { numbers[middle] }) },
            _ => Err(Fail::Unsupported),
        }
    }
}
