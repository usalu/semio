//! 🔤 Converts worksheet values to concise or formula-readable text.

use super::{array_calculation::worksheet_array_values, text::MAX_TEXT, Calc, Eval, Expr, Fail, Val, VALUE};

impl Calc<'_> {
    fn strict_text(&self, home: usize, arguments: &[Option<Expr>]) -> Eval<bool> {
        if !(1..=2).contains(&arguments.len()) { return Err(VALUE); }
        match arguments.get(1).and_then(Option::as_ref).map_or(Ok(0.0), |format| self.scalar(home, format)?.number())? {
            0.0 => Ok(false),
            1.0 => Ok(true),
            _ => Err(VALUE),
        }
    }

    pub(super) fn value_to_text_function(&self, home: usize, arguments: &[Option<Expr>]) -> Eval<Val> {
        let strict = self.strict_text(home, arguments)?;
        let value = self.argument(home, arguments, 0);
        if matches!(value, Ok(Val::Empty)) { return Err(Fail::Unsupported); }
        let text = text_value(value, strict)?;
        self.spend(1 + text.len().div_ceil(32))?;
        if text.chars().count() > MAX_TEXT { return Err(VALUE); }
        Ok(Val::Text(text))
    }

    pub(super) fn array_to_text_function(&self, home: usize, arguments: &[Option<Expr>]) -> Eval<Val> {
        let strict = self.strict_text(home, arguments)?;
        let expression = arguments[0].as_ref().ok_or(VALUE)?;
        let (_, columns, values) = worksheet_array_values(self, home, expression)?;
        let mut output = String::new();
        let mut length = 0;
        if strict { output.push('{'); length = 2; }
        for (index, value) in values.into_iter().enumerate() {
            if index != 0 {
                let separator = if !strict { ", " } else if index % columns == 0 { ";" } else { "," };
                length += separator.len();
                output.push_str(separator);
            }
            let text = text_value(value, strict)?;
            self.spend(1 + text.len().div_ceil(32))?;
            length += text.chars().count();
            if length > MAX_TEXT { return Err(VALUE); }
            output.push_str(&text);
        }
        if strict { output.push('}'); }
        Ok(Val::Text(output))
    }
}

fn text_value(value: Eval<Val>, strict: bool) -> Eval<String> {
    match value {
        Ok(Val::Text(text)) if strict => Ok(format!("\"{}\"", text.replace('"', "\"\""))),
        Ok(value) => Ok(value.text()),
        Err(Fail::Excel(error)) => Ok(error.to_owned()),
        Err(error) => Err(error),
    }
}
