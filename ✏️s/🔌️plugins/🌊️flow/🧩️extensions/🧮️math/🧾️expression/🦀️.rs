//! 🧾️ Formula parser and evaluator: a formula text with named variables becomes a postfix program that runs on a stack.
//! Precedence from weak to strong: `+ -`, `* / %`, sign, `^` (right associative). @see ../🧪️tests/🧫️fixtures/🔣️.json

use super::declaration::{channel, text, Declaration, NUMBER};
use super::functions::{self, Refusal};
use flow_extension_sdk::authoring::{atom_of, number, outputs, read_text};
use flow_extension_sdk::immediate_operator;
use neural_engine::{Atom, Dictionary, EvalError, Registry, Value, VariadicSpec};

const MAXIMUM_CHARACTERS: usize = 4096;
const MAXIMUM_DEPTH: usize = 64;
const VARIABLES: &str = "variables";

type Operation = fn(&[f64]) -> Result<f64, Refusal>;

struct Function {
    name: &'static str,
    minimum: usize,
    maximum: usize,
    operation: Operation,
}

const fn function(name: &'static str, minimum: usize, maximum: usize, operation: Operation) -> Function {
    Function { name, minimum, maximum, operation }
}

const FUNCTIONS: &[Function] = &[
    function("sin", 1, 1, |a| Ok(a[0].sin())),
    function("cos", 1, 1, |a| Ok(a[0].cos())),
    function("tan", 1, 1, |a| Ok(a[0].tan())),
    function("asin", 1, 1, |a| functions::arc_sine(a[0])),
    function("acos", 1, 1, |a| functions::arc_cosine(a[0])),
    function("atan", 1, 1, |a| Ok(a[0].atan())),
    function("atan2", 2, 2, |a| Ok(a[0].atan2(a[1]))),
    function("sinh", 1, 1, |a| Ok(a[0].sinh())),
    function("cosh", 1, 1, |a| Ok(a[0].cosh())),
    function("tanh", 1, 1, |a| Ok(a[0].tanh())),
    function("degrees", 1, 1, |a| Ok(a[0].to_degrees())),
    function("radians", 1, 1, |a| Ok(a[0].to_radians())),
    function("sqrt", 1, 1, |a| functions::root(a[0], 2.0)),
    function("root", 2, 2, |a| functions::root(a[0], a[1])),
    function("exp", 1, 1, |a| Ok(a[0].exp())),
    function("ln", 1, 1, |a| functions::natural_logarithm(a[0])),
    function("log", 1, 2, |a| functions::logarithm(a[0], a.get(1).copied().unwrap_or(10.0))),
    function("pow", 2, 2, |a| functions::power(a[0], a[1])),
    function("abs", 1, 1, |a| Ok(a[0].abs())),
    function("sign", 1, 1, |a| Ok(functions::sign(a[0]))),
    function("floor", 1, 1, |a| Ok(a[0].floor())),
    function("ceil", 1, 1, |a| Ok(a[0].ceil())),
    function("round", 1, 1, |a| Ok(a[0].round())),
    function("snap", 2, 2, |a| functions::snap(a[0], a[1])),
    function("truncate", 1, 1, |a| Ok(a[0].trunc())),
    function("fraction", 1, 1, |a| Ok(a[0].fract())),
    function("factorial", 1, 1, |a| functions::factorial(a[0])),
    function("min", 1, usize::MAX, |a| Ok(a.iter().copied().fold(f64::INFINITY, f64::min))),
    function("max", 1, usize::MAX, |a| Ok(a.iter().copied().fold(f64::NEG_INFINITY, f64::max))),
    function("clamp", 3, 3, |a| functions::clamp(a[0], a[1], a[2])),
    function("lerp", 3, 3, |a| Ok(functions::lerp(a[0], a[1], a[2]))),
    function("smoothStep", 3, 3, |a| functions::smooth_step(a[0], a[1], a[2])),
];

enum Instruction {
    Push(f64),
    Load(String, usize),
    Negate,
    Binary(char, usize),
    Call(&'static Function, usize, usize),
}

struct Parser<'a> {
    text: &'a str,
    at: usize,
    depth: usize,
    program: Vec<Instruction>,
}

impl Parser<'_> {
    fn position(&self, at: usize) -> usize {
        self.text[..at].chars().count() + 1
    }

    fn fail<T>(&self, message: impl std::fmt::Display, at: usize) -> Result<T, String> {
        Err(format!("{message} at position {}", self.position(at)))
    }

    fn peek(&mut self) -> Option<char> {
        let rest = &self.text[self.at..];
        let trimmed = rest.trim_start();
        self.at += rest.len() - trimmed.len();
        trimmed.chars().next()
    }

    fn take(&mut self, expected: char) -> bool {
        let found = self.peek() == Some(expected);
        if found {
            self.at += expected.len_utf8();
        }
        found
    }

    fn expect(&mut self, expected: char) -> Result<(), String> {
        if self.take(expected) {
            return Ok(());
        }
        let at = self.at;
        self.fail(format_args!("expected {expected}"), at)
    }

    fn sum(&mut self) -> Result<(), String> {
        self.product()?;
        while let Some(operator @ ('+' | '-')) = self.peek() {
            let at = self.at;
            self.at += 1;
            self.product()?;
            self.program.push(Instruction::Binary(operator, self.position(at)));
        }
        Ok(())
    }

    fn product(&mut self) -> Result<(), String> {
        self.signed()?;
        while let Some(operator @ ('*' | '/' | '%')) = self.peek() {
            let at = self.at;
            self.at += 1;
            self.signed()?;
            self.program.push(Instruction::Binary(operator, self.position(at)));
        }
        Ok(())
    }

    fn signed(&mut self) -> Result<(), String> {
        self.depth += 1;
        if self.depth > MAXIMUM_DEPTH {
            let at = self.at;
            return self.fail("the formula is nested too deeply", at);
        }
        if self.take('-') {
            self.signed()?;
            self.program.push(Instruction::Negate);
        } else if self.take('+') {
            self.signed()?;
        } else {
            self.primary()?;
            let at = self.at;
            if self.take('^') {
                self.signed()?;
                self.program.push(Instruction::Binary('^', self.position(at)));
            }
        }
        self.depth -= 1;
        Ok(())
    }

    fn primary(&mut self) -> Result<(), String> {
        let next = self.peek();
        let at = self.at;
        match next {
            Some('(') => {
                self.at += 1;
                self.sum()?;
                self.expect(')')
            }
            Some(digit) if digit.is_ascii_digit() || digit == '.' => self.literal(),
            Some(letter) if letter.is_alphabetic() || letter == '_' => self.name(),
            Some(other) => self.fail(format_args!("unexpected {other}"), at),
            None => self.fail("the formula ends too early", at),
        }
    }

    fn digits(&self, from: usize) -> usize {
        from + self.text[from..].bytes().take_while(u8::is_ascii_digit).count()
    }

    fn literal(&mut self) -> Result<(), String> {
        let start = self.at;
        let mut end = self.digits(start);
        if self.text[end..].starts_with('.') {
            end = self.digits(end + 1);
        }
        if let Some(exponent) = self.text[end..].strip_prefix(['e', 'E']) {
            let signed = usize::from(exponent.starts_with(['+', '-']));
            if exponent[signed..].starts_with(|c: char| c.is_ascii_digit()) {
                end = self.digits(end + 1 + signed);
            }
        }
        let Ok(value) = self.text[start..end].parse::<f64>() else {
            return self.fail("this is not a number", start);
        };
        if !value.is_finite() {
            return self.fail("the number is too large", start);
        }
        self.at = end;
        self.program.push(Instruction::Push(value));
        Ok(())
    }

    fn name(&mut self) -> Result<(), String> {
        let start = self.at;
        let length = self.text[start..].find(|c: char| !(c.is_alphanumeric() || c == '_')).unwrap_or(self.text.len() - start);
        self.at = start + length;
        let text = self.text;
        let name = &text[start..start + length];
        if !self.take('(') {
            self.program.push(Instruction::Load(name.to_owned(), self.position(start)));
            return Ok(());
        }
        let Some(function) = FUNCTIONS.iter().find(|function| function.name == name) else {
            return self.fail(format_args!("unknown function {name}"), start);
        };
        let mut arguments = 0;
        if !self.take(')') {
            loop {
                self.sum()?;
                arguments += 1;
                if !self.take(',') {
                    break;
                }
            }
            self.expect(')')?;
        }
        if arguments < function.minimum || arguments > function.maximum {
            return self.fail(format_args!("{name} does not take {arguments} arguments"), start);
        }
        self.program.push(Instruction::Call(function, arguments, self.position(start)));
        Ok(())
    }
}

fn parse(formula: &str) -> Result<Vec<Instruction>, String> {
    if formula.chars().count() > MAXIMUM_CHARACTERS {
        return Err(format!("the formula is longer than {MAXIMUM_CHARACTERS} characters"));
    }
    let mut parser = Parser { text: formula, at: 0, depth: 0, program: Vec::new() };
    if parser.peek().is_none() {
        return Err("the formula is empty".into());
    }
    parser.sum()?;
    if let Some(rest) = parser.peek() {
        let at = parser.at;
        let hint = if rest == ',' { " (write decimals with a point)" } else { "" };
        return parser.fail(format_args!("unexpected {rest}{hint}"), at);
    }
    Ok(parser.program)
}

fn constant(name: &str) -> Option<f64> {
    match name {
        "pi" | "π" => Some(std::f64::consts::PI),
        "tau" | "τ" => Some(std::f64::consts::TAU),
        "e" => Some(std::f64::consts::E),
        _ => None,
    }
}

fn run(program: &[Instruction], variable: impl Fn(&str) -> Result<Option<f64>, String>) -> Result<f64, String> {
    let mut stack: Vec<f64> = Vec::new();
    for instruction in program {
        let value = match instruction {
            Instruction::Push(value) => *value,
            Instruction::Load(name, position) => variable(name)?.or_else(|| constant(name)).ok_or_else(|| format!("{name} has no value at position {position}"))?,
            Instruction::Negate => -stack.pop().unwrap_or_default(),
            Instruction::Binary(operator, position) => {
                let (right, left) = (stack.pop().unwrap_or_default(), stack.pop().unwrap_or_default());
                if right == 0.0 && matches!(operator, '/' | '%') {
                    return Err(format!("divide by zero at position {position}"));
                }
                let value = match operator {
                    '+' => left + right,
                    '-' => left - right,
                    '*' => left * right,
                    '/' => left / right,
                    '%' => left % right,
                    _ => functions::power(left, right).map_err(|refusal| format!("{refusal} at position {position}"))?,
                };
                if !value.is_finite() {
                    return Err(format!("the result is not a finite number at position {position}"));
                }
                value
            }
            Instruction::Call(function, arguments, position) => {
                let from = stack.len() - arguments;
                let value = (function.operation)(&stack[from..]).map_err(|refusal| format!("{refusal} at position {position}"))?;
                if !value.is_finite() {
                    return Err(format!("the result is not a finite number at position {position}"));
                }
                stack.truncate(from);
                value
            }
        };
        stack.push(value);
    }
    Ok(stack.pop().unwrap_or_default())
}

fn lookup<'a>(input: &'a Dictionary, name: &str) -> Option<&'a Value> {
    let slots = input.get(VARIABLES).and_then(Value::as_dictionary);
    let mut letters = name.bytes();
    let numbered = match (letters.next(), letters.next()) {
        (Some(letter), None) if letter.is_ascii_lowercase() => slots.and_then(|slots| slots.get(&(letter - b'a').to_string())),
        _ => None,
    };
    numbered.or_else(|| slots.and_then(|slots| slots.get(name))).or_else(|| input.get(name).filter(|_| name != VARIABLES && name != "formula"))
}

fn formula_of(input: &Dictionary) -> Result<&str, EvalError> {
    match input.get(VARIABLES).and_then(Value::as_dictionary).filter(|slots| slots.get("formula").is_some()) {
        Some(slots) => read_text(slots, "formula"),
        None => read_text(input, "formula"),
    }
}

immediate_operator!(
    /// 🧾️ Evaluates a formula; variadic slot 0 is `a`, slot 1 is `b`, a named slot keeps its name.
    Expression, |input| {
        let program = parse(formula_of(input)?).map_err(EvalError::InvalidInput)?;
        let value = run(&program, |name| match lookup(input, name).filter(|value| !value.is_null()) {
            Some(value) => atom_of(value).and_then(Atom::as_f64).filter(|value| value.is_finite()).map(Some).ok_or_else(|| format!("{name} is not a finite number")),
            None => Ok(None),
        })
        .map_err(EvalError::InvalidInput)?;
        Ok(outputs([("result", number(value)?)]))
    }
);

/// 📦️ Registers the formula operator.
pub(super) fn register(registry: &mut Registry) {
    let mut info = Declaration { id: "math.expression", name: "Expression", abbreviation: "Expr", icon: "🧾️", group: "Functions", summary: "Computes a formula such as a*sin(b)+c^2 from its inputs a, b, c." }
        .info(vec![text("F", "Form", "formula", "Formula", "1+1")], vec![channel("R", "Res", "result", "Result", NUMBER)]);
    info.variadic_input = Some(VariadicSpec { slot_key: VARIABLES.into(), min: 0, max: Some(26) });
    super::declaration::register_signatures(registry, info, &[], NUMBER, || Box::new(Expression));
}
