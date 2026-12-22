//! 🧷️ Resolves worksheet LET bindings within the formula that declares them.

use super::{Area, Calc, Cell, Eval, Expr, Fail, Operand, Val, NUM, VALUE};

impl Calc<'_> {
    pub(super) fn let_function(&self, home: usize, arguments: &[Option<Expr>]) -> Eval<Val> {
        let (body, declarations) = arguments.split_last().ok_or(VALUE)?;
        if declarations.is_empty() || declarations.len() > 252 || declarations.len() % 2 != 0 {
            return Err(VALUE);
        }
        let mut bindings = Vec::new();
        for pair in declarations.chunks_exact(2) {
            let [Some(Expr::Name(name)), Some(initializer)] = pair else {
                return Err(VALUE);
            };
            let name = normalize(name);
            if name.is_empty() || matches!(name.as_str(), "c" | "r" | "true" | "false") {
                return Err(VALUE);
            }
            let expression = resolve(self, initializer, &bindings, &mut Vec::new())?;
            let evaluated = self.capture_binding(home, &expression)?;
            bindings.push((name, evaluated));
        }
        let body = resolve(self, body.as_ref().ok_or(VALUE)?, &bindings, &mut Vec::new())?;
        self.scalar(home, &body)
    }

    fn capture_binding(&self, home: usize, expression: &Expr) -> Eval<Expr> {
        if matches!(expression, Expr::Array { .. } | Expr::Omitted) { return Ok(expression.clone()); }
        if let Expr::Call(name, arguments) = expression {
            if name == "LAMBDA" { lambda_parts(arguments)?; return Ok(expression.clone()); }
        }
        match self.operand(home, expression) {
            Ok(Operand::Value(Val::Num(number))) => Ok(Expr::Num(number)),
            Ok(Operand::Value(Val::Text(text))) => Ok(Expr::Str(text)),
            Ok(Operand::Value(Val::Bool(flag))) => Ok(Expr::Bool(flag)),
            Ok(Operand::Value(Val::Empty)) => Ok(Expr::Num(0.0)),
            Ok(Operand::Area(area)) => Ok(self.bound_reference(area)),
            Err(Fail::Excel(error)) => Ok(Expr::Error(error)),
            Err(failure) => Err(failure),
        }
    }

    pub(super) fn lambda_arity(&self, expression: &Expr, arity: usize) -> Eval<()> {
        let Expr::Call(name, arguments) = expression else { return Err(VALUE) };
        if name != "LAMBDA" || lambda_parts(arguments)?.0.len() != arity { return Err(VALUE); }
        Ok(())
    }

    pub(super) fn lambda_uncalled(&self, arguments: &[Option<Expr>]) -> Eval<Val> {
        lambda_parts(arguments)?;
        Err(Fail::Excel("#CALC!"))
    }

    fn with_lambda_depth<T>(&self, action: impl FnOnce() -> Eval<T>) -> Eval<T> {
        if *self.lambda_depth.borrow() >= 64 { return Err(NUM); }
        *self.lambda_depth.borrow_mut() += 1;
        let result = action();
        *self.lambda_depth.borrow_mut() -= 1;
        result
    }

    pub(super) fn lambda_invoke(&self, home: usize, callee: &Expr, arguments: &[Option<Expr>]) -> Eval<Val> {
        self.with_lambda_depth(|| {
            let body = self.lambda_prepare(home, callee, arguments)?;
            self.scalar(home, &body)
        })
    }

    fn lambda_prepare(&self, home: usize, callee: &Expr, arguments: &[Option<Expr>]) -> Eval<Expr> {
        self.with_lambda_depth(|| {
            let nested;
            let callable = match callee {
                Expr::Invoke(inner, values) => { nested = self.lambda_prepare(home, inner, values)?; &nested }
                other => other,
            };
            let Expr::Call(name, declaration) = callable else { return Err(VALUE) };
            if name != "LAMBDA" { return Err(VALUE); }
            let (parameters, body) = lambda_parts(declaration)?;
            if arguments.len() != parameters.len() { return Err(VALUE); }
            let mut bindings = Vec::with_capacity(parameters.len());
            for (name, value) in parameters.into_iter().zip(arguments) {
                let value = match value { Some(value) => self.capture_binding(home, value)?, None => Expr::Omitted };
                bindings.push((name, value));
            }
            resolve(self, body, &bindings, &mut Vec::new())
        })
    }

    fn bound_reference(&self, area: Area) -> Expr {
        let first = Cell { sheet: None, row: area.rows.0, col: area.cols.0, absolute_row: true, absolute_col: true };
        let last = Cell { sheet: None, row: area.rows.1, col: area.cols.1, absolute_row: true, absolute_col: true };
        let first_sheet = self.workbook.sheets[area.first_sheet].name.clone();
        if area.first_sheet != area.last_sheet {
            let last_sheet = self.workbook.sheets[area.last_sheet].name.clone();
            return Expr::SheetSpan { first_sheet, last_sheet, first, last };
        }
        let first = Cell { sheet: Some(first_sheet), ..first };
        if first.row == last.row && first.col == last.col {
            Expr::Cell(first)
        } else {
            Expr::Range(first, last)
        }
    }
}

fn lambda_parts(arguments: &[Option<Expr>]) -> Eval<(Vec<String>, &Expr)> {
    let (body, parameters) = arguments.split_last().ok_or(VALUE)?;
    if parameters.len() > 253 { return Err(VALUE); }
    let mut names = Vec::with_capacity(parameters.len());
    for parameter in parameters {
        let Some(Expr::Name(name)) = parameter else { return Err(VALUE) };
        let name = normalize(name);
        if name.is_empty() || name.contains('.') || matches!(name.as_str(), "true" | "false") || names.contains(&name) { return Err(VALUE); }
        names.push(name);
    }
    Ok((names, body.as_ref().ok_or(VALUE)?))
}

fn normalize(name: &str) -> String {
    let lowercase = name.to_lowercase();
    lowercase.strip_prefix("_xlpm.").or_else(|| lowercase.strip_prefix("xlpm.")).map(str::to_owned).unwrap_or(lowercase)
}

fn resolve(calc: &Calc<'_>, expression: &Expr, bindings: &[(String, Expr)], shadows: &mut Vec<String>) -> Eval<Expr> {
    calc.spend(1)?;
    Ok(match expression {
        Expr::Name(name) => {
            let name = normalize(name);
            if shadows.contains(&name) {
                expression.clone()
            } else {
                bindings.iter().rev().find(|(candidate, _)| *candidate == name).map_or_else(|| expression.clone(), |(_, value)| value.clone())
            }
        }
        Expr::Neg(inner) => Expr::Neg(Box::new(resolve(calc, inner, bindings, shadows)?)),
        Expr::Percent(inner) => Expr::Percent(Box::new(resolve(calc, inner, bindings, shadows)?)),
        Expr::Binary(operator, left, right) => Expr::Binary(*operator, Box::new(resolve(calc, left, bindings, shadows)?), Box::new(resolve(calc, right, bindings, shadows)?)),
        Expr::Compare(operator, left, right) => Expr::Compare(operator, Box::new(resolve(calc, left, bindings, shadows)?), Box::new(resolve(calc, right, bindings, shadows)?)),
        Expr::Invoke(callee, args) => Expr::Invoke(Box::new(resolve(calc, callee, bindings, shadows)?), args.iter().map(|arg| arg.as_ref().map(|item| resolve(calc, item, bindings, shadows)).transpose()).collect::<Eval<Vec<_>>>()?),
        Expr::Call(name, args) if name == "LAMBDA" => {
            let (parameters, body) = lambda_parts(args)?;
            let previous = shadows.len();
            shadows.extend(parameters);
            let body = resolve(calc, body, bindings, shadows)?;
            shadows.truncate(previous);
            let mut declaration = args[..args.len()-1].to_vec();
            declaration.push(Some(body));
            Expr::Call(name.clone(), declaration)
        }
        Expr::Call(name, args) if name == "LET" => {
            let Some((body, declarations)) = args.split_last() else {
                return Err(VALUE);
            };
            if declarations.len() % 2 != 0 {
                return Err(VALUE);
            }
            let previous = shadows.len();
            let mut resolved = Vec::with_capacity(args.len());
            for pair in declarations.chunks_exact(2) {
                let [Some(Expr::Name(parameter)), Some(initializer)] = pair else {
                    return Err(VALUE);
                };
                resolved.push(pair[0].clone());
                resolved.push(Some(resolve(calc, initializer, bindings, shadows)?));
                shadows.push(normalize(parameter));
            }
            resolved.push(body.as_ref().map(|body| resolve(calc, body, bindings, shadows)).transpose()?);
            shadows.truncate(previous);
            Expr::Call(name.clone(), resolved)
        }
        Expr::Call(name, args) => {
            let args = args.iter().map(|arg| arg.as_ref().map(|item| resolve(calc, item, bindings, shadows)).transpose()).collect::<Eval<Vec<_>>>()?;
            let key = normalize(name);
            match bindings.iter().rev().find(|(candidate, _)| *candidate == key).filter(|_| !shadows.contains(&key)) {
                Some((_, callable @ Expr::Call(function, _))) if function == "LAMBDA" => Expr::Invoke(Box::new(callable.clone()), args),
                _ => Expr::Call(name.clone(), args),
            }
        }
        _ => expression.clone(),
    })
}
