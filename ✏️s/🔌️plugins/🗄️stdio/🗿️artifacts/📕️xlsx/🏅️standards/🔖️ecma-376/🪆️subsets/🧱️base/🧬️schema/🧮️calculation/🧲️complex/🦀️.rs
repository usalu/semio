//! 🧲️ Spreadsheet complex-number arithmetic and text values.

use super::*;

mod transcendental;

#[derive(Clone, Copy)]
struct Complex { real: f64, imaginary: f64, suffix: Option<char> }

impl Complex {
    fn parse(value: Val) -> Eval<Self> {
        let text = match value {
            Val::Num(real) => return Ok(Self { real, imaginary: 0.0, suffix: None }),
            Val::Empty => return Ok(Self { real: 0.0, imaginary: 0.0, suffix: None }),
            Val::Bool(_) => return Err(VALUE),
            Val::Text(text) => text,
        };
        if text.trim() != text || text.is_empty() { return Err(NUM); }
        let suffix = text.chars().last().filter(|character| matches!(character, 'i' | 'j'));
        let Some(suffix) = suffix else { return Ok(Self { real: parse_number(&text).ok_or(NUM)?, imaginary: 0.0, suffix: None }); };
        let body = &text[..text.len() - 1];
        let mut split = None;
        let mut previous = None;
        for (index, character) in body.char_indices() {
            if index > 0 && matches!(character, '+' | '-') && !matches!(previous, Some('e' | 'E')) { split = Some(index); }
            previous = Some(character);
        }
        let (real, imaginary) = if let Some(index) = split { (parse_number(&body[..index]).ok_or(NUM)?, &body[index..]) } else { (0.0, body) };
        let imaginary = match imaginary { "" | "+" => 1.0, "-" => -1.0, text => parse_number(text).ok_or(NUM)? };
        Ok(Self { real, imaginary: if imaginary == 0.0 { 0.0 } else { imaginary }, suffix: Some(suffix) })
    }

    fn multiplied(self, other: Self) -> Self {
        let real = self.real * other.real - self.imaginary * other.imaginary;
        let imaginary = self.real * other.imaginary + self.imaginary * other.real;
        Self { real, imaginary, ..self }
    }

    fn divided(self, other: Self) -> Eval<Self> {
        let scale = other.real.abs().max(other.imaginary.abs());
        if scale == 0.0 || !scale.is_finite() { return Err(NUM); }
        let (c, d) = (other.real / scale, other.imaginary / scale);
        let denominator = c * c + d * d;
        let (a, b) = (self.real / scale, self.imaginary / scale);
        let real = (a * c + b * d) / denominator;
        let imaginary = (b * c - a * d) / denominator;
        Ok(Self { real, imaginary, ..self })
    }

    fn reciprocal(self) -> Eval<Self> {
        Self { real: 1.0, imaginary: 0.0, ..self }.divided(self)
    }

    fn combine_suffix(&mut self, other: Self) -> Eval<()> {
        if self.suffix.is_some() && other.suffix.is_some() && self.suffix != other.suffix { return Err(VALUE); }
        self.suffix = self.suffix.or(other.suffix);
        Ok(())
    }

    fn text(self) -> Eval<Val> {
        fn component(value: f64) -> Eval<String> {
            if !value.is_finite() { return Err(NUM); }
            if value == 0.0 { return Ok("0".into()); }
            if value.abs() < 1e-9 || value.abs() >= 1e15 { return Err(Fail::Unsupported); }
            let rounded = format!("{value:.14e}").parse::<f64>().map_err(|_| NUM)?;
            Ok(format_number(rounded))
        }
        let real = component(self.real)?;
        let imaginary = component(self.imaginary.abs())?;
        if self.imaginary == 0.0 { return Ok(Val::Text(real)); }
        let mut result = if self.real == 0.0 { String::new() } else { real };
        if self.imaginary < 0.0 { result.push('-'); } else if self.real != 0.0 { result.push('+'); }
        if imaginary != "1" { result.push_str(&imaginary); }
        result.push(self.suffix.unwrap_or('i'));
        Ok(Val::Text(result))
    }
}

impl Calc<'_> {
    fn complex_values(&self, home: usize, arguments: &[Option<Expr>]) -> Eval<Vec<Complex>> {
        let mut output = Vec::new();
        for argument in arguments {
            if output.len() >= 10000 { return Err(Fail::Unsupported); }
            match argument.as_ref().map(|expr| self.operand(home, expr)).transpose()? {
                None => output.push(Complex::parse(Val::Empty)?),
                Some(Operand::Value(value)) => output.push(Complex::parse(value)?),
                Some(Operand::Area(area)) if area.first_sheet == area.last_sheet && area.rows.0 == area.rows.1 && area.cols.0 == area.cols.1 => {
                    output.push(Complex::parse(self.cell_value(area.first_sheet, area.rows.0, area.cols.0)?)?);
                }
                Some(Operand::Area(area)) if area.first_sheet == area.last_sheet => {
                    let extent = u64::from(area.rows.1 - area.rows.0 + 1) * u64::from(area.cols.1 - area.cols.0 + 1);
                    if extent > 10000 { return Err(Fail::Unsupported); }
                    self.spend(extent as usize)?;
                    for value in self.area_values(area) {
                        if output.len() >= 10000 { return Err(Fail::Unsupported); }
                        match value? { Val::Empty => {}, Val::Bool(_) => return Err(VALUE), value => output.push(Complex::parse(value)?) }
                    }
                }
                Some(Operand::Area(_)) => return Err(Fail::Unsupported),
            }
        }
        Ok(output)
    }

    pub(super) fn complex_function(&self, home: usize, name: &str, arguments: &[Option<Expr>]) -> Eval<Val> {
        if name == "COMPLEX" {
            if !(2..=3).contains(&arguments.len()) { return Err(VALUE); }
            let real = self.argument(home, arguments, 0)?.number()?;
            let imaginary = self.argument(home, arguments, 1)?.number()?;
            let suffix = if arguments.get(2).is_some_and(Option::is_some) { match self.argument(home, arguments, 2)? { Val::Text(text) if text == "i" => 'i', Val::Text(text) if text == "j" => 'j', _ => return Err(VALUE) } } else { 'i' };
            return Complex { real, imaginary, suffix: Some(suffix) }.text();
        }
        let multiple = matches!(name, "IMSUM" | "IMPRODUCT");
        let expected = if matches!(name, "IMSUB" | "IMDIV" | "IMPOWER") { 2 } else { 1 };
        if if multiple { arguments.is_empty() || arguments.len() > 255 } else { arguments.len() != expected } { return Err(VALUE); }
        if !multiple {
            let first = Complex::parse(self.argument(home, arguments, 0)?)?;
            return match name {
                "IMREAL" => finite(first.real),
                "IMAGINARY" => finite(first.imaginary),
                "IMABS" => finite(first.real.hypot(first.imaginary)),
                "IMARGUMENT" if first.real == 0.0 && first.imaginary == 0.0 => Err(DIV0),
                "IMARGUMENT" => finite(first.imaginary.atan2(first.real)),
                "IMCONJUGATE" => Complex { imaginary: -first.imaginary, ..first }.text(),
                "IMEXP" => {
                    let magnitude = first.real.exp();
                    Complex { real: magnitude * first.imaginary.cos(), imaginary: magnitude * first.imaginary.sin(), ..first }.text()
                }
                "IMSQRT" => {
                    let radius = first.real.hypot(first.imaginary);
                    let (real, imaginary) = if first.imaginary == 0.0 {
                        if first.real < 0.0 { (0.0, (-first.real).sqrt()) } else { (first.real.sqrt(), 0.0) }
                    } else if first.real >= 0.0 {
                        let real = (radius / 2.0 + first.real / 2.0).sqrt();
                        (real, first.imaginary / (2.0 * real))
                    } else {
                        let imaginary = (radius / 2.0 - first.real / 2.0).sqrt().copysign(first.imaginary);
                        (first.imaginary / (2.0 * imaginary), imaginary)
                    };
                    Complex { real, imaginary, ..first }.text()
                }
                "IMSUB" | "IMDIV" => {
                    let second = Complex::parse(self.argument(home, arguments, 1)?)?;
                    let mut result = first;
                    result.combine_suffix(second)?;
                    if name == "IMSUB" { result.real -= second.real; result.imaginary -= second.imaginary; }
                    else { result = result.divided(second)?; }
                    result.text()
                }
                "IMPOWER" => first.transcendental(name, Some(self.argument(home, arguments, 1)?.number()?)),
                _ => first.transcendental(name, None),
            };
        }
        let values = self.complex_values(home, arguments)?;
        let mut values = values.into_iter();
        let Some(mut result) = values.next() else { return Err(Fail::Unsupported); };
        for value in values {
            result.combine_suffix(value)?;
            if name == "IMSUM" { result.real += value.real; result.imaginary += value.imaginary; }
            else { result = result.multiplied(value); }
            if !result.real.is_finite() || !result.imaginary.is_finite() { return Err(NUM); }
        }
        result.text()
    }
}
