//! 🧮️ Parsed SpreadsheetML scalar and array expression syntax.

use super::{column_index, XLSX_MAX_COLUMN, XLSX_MAX_ROW};

#[path = "🔎️content/🦀️.rs"]
pub mod content;
#[path = "📦️storage/🦀️.rs"]
mod storage;
pub use storage::{formula_editor_expression, workbook_storage_formula};
#[path = "🌐️notation/🦀️.rs"]
mod notation;
pub use notation::{formula_from_german, formula_to_german};

//#region 🔖️Syntax
/// 📍️ One formula cell reference.
#[derive(Clone, Debug, PartialEq)]
pub struct Cell {
    pub sheet: Option<String>,
    pub row: u32,
    pub col: u32,
    pub absolute_row: bool,
    pub absolute_col: bool,
}

/// 🧱️ A scalar admitted inside a rectangular array constant.
#[derive(Clone, Debug, PartialEq)]
pub enum ArrayLiteral { Number(f64), Text(String), Boolean(bool), Error(&'static str) }

/// 🧮️ Parsed formula expression.
#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    Num(f64),
    Str(String),
    Bool(bool),
    Error(&'static str),
    Omitted,
    Array { rows: usize, cols: usize, values: Vec<ArrayLiteral> },
    Cell(Cell),
    Range(Cell, Cell),
    SheetSpan { first_sheet: String, last_sheet: String, first: Cell, last: Cell },
    Name(String),
    Neg(Box<Expr>),
    Percent(Box<Expr>),
    Binary(char, Box<Expr>, Box<Expr>),
    Compare(&'static str, Box<Expr>, Box<Expr>),
    Call(String, Vec<Option<Expr>>),
    Invoke(Box<Expr>, Vec<Option<Expr>>),
}

/// 🚨️ Spreadsheet error literals supported by the calculator.
pub const ERROR_LITERALS: [&str; 9] = ["#CALC!", "#DIV/0!", "#N/A", "#NAME?", "#NULL!", "#NUM!", "#REF!", "#SPILL!", "#VALUE!"];

const MAX_NESTING: usize = 96;
const MAX_OPERATORS: usize = 512;
const MAX_ARRAY_LITERALS: usize = 1024;

struct NotationSpan {
    expression: std::ops::Range<usize>,
    reference: std::ops::Range<usize>,
    stored: bool,
    eta: bool,
}

struct Parser {
    chars: Vec<char>,
    at: usize,
    nesting: usize,
    operators: usize,
    spills: Option<Vec<NotationSpan>>,
}

impl Parser {
    fn nested<T>(&mut self, parse: impl FnOnce(&mut Self) -> Option<T>) -> Option<T> {
        if self.nesting >= MAX_NESTING { return None; }
        self.nesting += 1;
        let result = parse(self);
        self.nesting -= 1;
        result
    }

    fn count_operator(&mut self) -> Option<()> {
        self.operators += 1;
        (self.operators <= MAX_OPERATORS).then_some(())
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.at).copied()
    }

    fn skip(&mut self) {
        while self.peek().is_some_and(char::is_whitespace) {
            self.at += 1;
        }
    }

    fn eat(&mut self, text: &str) -> bool {
        self.skip();
        let wanted: Vec<char> = text.chars().collect();
        if self.chars[self.at..].starts_with(&wanted) {
            self.at += wanted.len();
            return true;
        }
        false
    }

    fn expression(&mut self) -> Option<Expr> {
        let mut left = self.concatenation()?;
        loop {
            let Some(operator) = ["<>", "<=", ">=", "=", "<", ">"].into_iter().find(|operator| self.eat(operator)) else { return Some(left) };
            let right = self.concatenation()?;
            self.count_operator()?;
            left = Expr::Compare(operator, Box::new(left), Box::new(right));
        }
    }

    fn concatenation(&mut self) -> Option<Expr> {
        let mut left = self.additive()?;
        while self.eat("&") {
            self.count_operator()?;
            left = Expr::Binary('&', Box::new(left), Box::new(self.additive()?));
        }
        Some(left)
    }

    fn additive(&mut self) -> Option<Expr> {
        let mut left = self.multiplicative()?;
        loop {
            let operator = if self.eat("+") { '+' } else if self.eat("-") { '-' } else { return Some(left) };
            self.count_operator()?;
            left = Expr::Binary(operator, Box::new(left), Box::new(self.multiplicative()?));
        }
    }

    fn multiplicative(&mut self) -> Option<Expr> {
        let mut left = self.power()?;
        loop {
            let operator = if self.eat("*") { '*' } else if self.eat("/") { '/' } else { return Some(left) };
            self.count_operator()?;
            left = Expr::Binary(operator, Box::new(left), Box::new(self.power()?));
        }
    }

    fn power(&mut self) -> Option<Expr> {
        let mut left = self.prefix()?;
        while self.eat("^") {
            self.count_operator()?;
            left = Expr::Binary('^', Box::new(left), Box::new(self.prefix()?));
        }
        Some(left)
    }

    fn prefix(&mut self) -> Option<Expr> {
        if self.eat("-") {
            return Some(Expr::Neg(Box::new(self.nested(Self::prefix)?)));
        }
        if self.eat("+") {
            return self.nested(Self::prefix);
        }
        self.skip();
        let start = self.at;
        let mut operand = self.primary()?;
        if matches!(operand, Expr::Cell(_)) && self.peek() == Some('#') {
            self.count_operator()?;
            let reference = start..self.at;
            self.at += 1;
            if let Some(spills) = &mut self.spills {
                spills.push(NotationSpan { expression: start..self.at, reference, stored: false, eta: false });
            }
            operand = Expr::Call("ANCHORARRAY".into(), vec![Some(operand)]);
        }
        loop {
            if self.eat("%") {
                self.count_operator()?;
                operand = Expr::Percent(Box::new(operand));
            } else if self.eat("(") {
                self.count_operator()?;
                operand = Expr::Invoke(Box::new(operand), self.nested(|parser| parser.arguments(None))?);
            } else { break; }
        }
        Some(operand)
    }

    fn primary(&mut self) -> Option<Expr> {
        self.skip();
        match self.peek()? {
            '{' => self.array_literal(),
            '(' => {
                self.at += 1;
                let inner = self.nested(Self::expression)?;
                self.eat(")").then_some(inner)
            }
            '"' => self.delimited('"').map(Expr::Str),
            '#' => {
                let rest: String = self.chars[self.at..].iter().collect();
                let literal = ERROR_LITERALS.into_iter().find(|literal| rest.to_ascii_uppercase().starts_with(literal))?;
                self.at += literal.len();
                Some(Expr::Error(literal))
            }
            '\'' => {
                let sheet = self.delimited('\'')?;
                if self.peek()? != '!' { return None }
                self.at += 1;
                match sheet.split_once(':') {
                    Some((first, last)) => self.sheet_span(first.to_owned(), last.to_owned()),
                    None => self.reference(Some(sheet)),
                }
            }
            '0'..='9' | '.' => self.number(),
            _ => self.word(),
        }
    }

    fn array_literal(&mut self) -> Option<Expr> {
        self.at += 1;
        let mut values = Vec::new();
        let (mut rows, mut width, mut current) = (0usize, None, 0usize);
        loop {
            values.push(self.array_value()?);
            if values.len() > MAX_ARRAY_LITERALS { return None; }
            current += 1;
            if self.eat(",") { continue; }
            if width.is_some_and(|expected| expected != current) { return None; }
            width = Some(current);
            rows += 1;
            current = 0;
            if self.eat("}") { return Some(Expr::Array { rows, cols: width?, values }); }
            if !self.eat(";") { return None; }
        }
    }

    fn array_value(&mut self) -> Option<ArrayLiteral> {
        self.skip();
        match self.peek()? {
            '"' => self.delimited('"').map(ArrayLiteral::Text),
            '#' => {
                let rest: String = self.chars[self.at..].iter().collect();
                let literal = ERROR_LITERALS.into_iter().find(|literal| rest.to_ascii_uppercase().starts_with(literal))?;
                self.at += literal.len();
                Some(ArrayLiteral::Error(literal))
            }
            '+' | '-' | '0'..='9' | '.' => {
                let sign = match self.peek() { Some('-') => { self.at += 1; -1.0 }, Some('+') => { self.at += 1; 1.0 }, _ => 1.0 };
                let Expr::Num(number) = self.number()? else { return None };
                number.is_finite().then_some(ArrayLiteral::Number(sign * number))
            }
            _ => {
                let word = self.run();
                if word.eq_ignore_ascii_case("TRUE") { Some(ArrayLiteral::Boolean(true)) }
                else if word.eq_ignore_ascii_case("FALSE") { Some(ArrayLiteral::Boolean(false)) }
                else { None }
            }
        }
    }

    fn delimited(&mut self, quote: char) -> Option<String> {
        self.at += 1;
        let mut text = String::new();
        loop {
            let character = self.peek()?;
            self.at += 1;
            if character == quote {
                if self.peek() != Some(quote) { return Some(text) }
                self.at += 1;
            }
            text.push(character);
        }
    }

    fn number(&mut self) -> Option<Expr> {
        let start = self.at;
        while self.peek().is_some_and(|c| c.is_ascii_digit() || c == '.') {
            self.at += 1;
        }
        if matches!(self.peek(), Some('e' | 'E')) {
            let mark = self.at;
            self.at += 1;
            if matches!(self.peek(), Some('+' | '-')) {
                self.at += 1;
            }
            if self.peek().is_some_and(|c| c.is_ascii_digit()) {
                while self.peek().is_some_and(|c| c.is_ascii_digit()) {
                    self.at += 1;
                }
            } else {
                self.at = mark;
            }
        }
        if matches!(self.peek(), Some(':' | '!')) {
            self.at = start;
            return self.word();
        }
        self.chars[start..self.at].iter().collect::<String>().parse().ok().map(Expr::Num)
    }

    fn run(&mut self) -> String {
        let start = self.at;
        while self.peek().is_some_and(|c| c.is_alphanumeric() || matches!(c, '_' | '.' | '$')) {
            self.at += 1;
        }
        self.chars[start..self.at].iter().collect()
    }

    fn word(&mut self) -> Option<Expr> {
        let start = self.at;
        let word = self.run();
        if word.is_empty() {
            return None;
        }
        match self.peek() {
            Some('!') => {
                self.at += 1;
                self.reference(Some(word))
            }
            Some('(') => {
                self.at += 1;
                let name = word.to_ascii_uppercase();
                let worksheet = name.strip_prefix("_XLFN._XLWS.").or_else(|| name.strip_prefix("_XLFN."));
                let call = worksheet.filter(|name| !name.is_empty()).unwrap_or(&name);
                let argument_start = self.at;
                let eta_index = match call { "GROUPBY" => Some(2), "PIVOTBY" => Some(3), _ => None };
                let arguments = self.nested(|parser| parser.arguments(eta_index))?;
                if call == "ANCHORARRAY" && matches!(arguments.as_slice(), [Some(Expr::Cell(_))]) {
                    if let Some(spills) = &mut self.spills {
                        spills.push(NotationSpan { expression: start..self.at, reference: argument_start..self.at - 1, stored: true, eta: false });
                    }
                }
                Some(Expr::Call(call.to_owned(), arguments))
            }
            Some(':') => {
                self.at += 1;
                let last = self.run();
                if self.peek() == Some('!') {
                    self.at += 1;
                    self.sheet_span(word, last)
                } else {
                    let (first, last) = span_cells(&word, &last)?;
                    Some(Expr::Range(first, last))
                }
            }
            _ => match cell_of(&word, None) {
                Some(cell) => Some(Expr::Cell(cell)),
                None if word.eq_ignore_ascii_case("TRUE") => Some(Expr::Bool(true)),
                None if word.eq_ignore_ascii_case("FALSE") => Some(Expr::Bool(false)),
                None => Some(Expr::Name(word)),
            }
        }
    }

    fn sheet_span(&mut self, first_sheet: String, last_sheet: String) -> Option<Expr> {
        if [&first_sheet, &last_sheet].iter().any(|name| name.is_empty() || name.contains(['[', ']', ':'])) {
            return None;
        }
        let start = self.run();
        let end = if self.peek() == Some(':') {
            self.at += 1;
            Some(self.run())
        } else {
            None
        };
        let (first, last) = match end {
            Some(end) => span_cells(&start, &end)?,
            None => {
                let cell = cell_of(&start, None)?;
                (cell.clone(), cell)
            }
        };
        Some(Expr::SheetSpan { first_sheet, last_sheet, first, last })
    }

    fn reference(&mut self, sheet: Option<String>) -> Option<Expr> {
        let word = self.run();
        if self.peek() != Some(':') { return cell_of(&word, sheet).map(Expr::Cell) }
        self.at += 1;
        let (mut first, last) = span_cells(&word, &self.run())?;
        first.sheet = sheet;
        Some(Expr::Range(first, last))
    }

    fn arguments(&mut self, eta_index: Option<usize>) -> Option<Vec<Option<Expr>>> {
        let mut arguments = Vec::new();
        if self.eat(")") {
            return Some(arguments);
        }
        loop {
            self.skip();
            let start = self.at;
            let mut argument = if matches!(self.peek(), Some(',' | ')')) { None } else { Some(self.expression()?) };
            if eta_index == Some(arguments.len()) {
                if let Some(Expr::Name(name)) = &mut argument {
                    if let Some(reducer) = eta_reducer(name) {
                        let prefix = name.len() - reducer.len();
                        let end = start + name.len();
                        if end <= self.at && self.chars[start..end].iter().copied().eq(name.chars()) {
                            if let Some(spills) = &mut self.spills {
                                spills.push(NotationSpan { expression: start..end, reference: start + prefix..end, stored: prefix != 0, eta: true });
                            }
                            *name = reducer.to_ascii_uppercase();
                        }
                    }
                }
            }
            arguments.push(argument);
            if self.eat(")") {
                return Some(arguments);
            }
            if !self.eat(",") {
                return None;
            }
        }
    }
}

fn eta_reducer(name: &str) -> Option<&str> {
    let name = match name.get(..7) {
        Some(prefix) if prefix.eq_ignore_ascii_case("_xleta.") => &name[7..],
        _ => name,
    };
    ["SUM", "COUNT", "AVERAGE", "MIN", "MAX"].iter().any(|entry| name.eq_ignore_ascii_case(entry)).then_some(name)
}

fn cell_of(word: &str, sheet: Option<String>) -> Option<Cell> {
    let bare = word.replacen('$', "", 2);
    let letters = bare.trim_end_matches(|c: char| c.is_ascii_digit());
    let digits = &bare[letters.len()..];
    let col = column_index(letters).filter(|col| letters.len() <= 3 && *col <= XLSX_MAX_COLUMN)?;
    let row = digits.parse::<u32>().ok().filter(|row| (1..=XLSX_MAX_ROW).contains(row))?;
    Some(Cell { sheet, row, col, absolute_col: word.starts_with('$'), absolute_row: word[..word.len() - digits.len()].ends_with('$') })
}

fn span_cells(first_word: &str, last_word: &str) -> Option<(Cell, Cell)> {
    if let (Some(first), Some(last)) = (cell_of(first_word, None), cell_of(last_word, None)) {
        return Some((first, last));
    }
    let column = |word: &str, row| {
        let letters = word.trim_start_matches('$');
        let col = column_index(letters).filter(|col| letters.len() <= 3 && *col <= XLSX_MAX_COLUMN)?;
        Some(Cell { sheet: None, row, col, absolute_row: true, absolute_col: word.starts_with('$') })
    };
    if let (Some(first), Some(last)) = (column(first_word, 1), column(last_word, XLSX_MAX_ROW)) {
        return Some((first, last));
    }
    let row = |word: &str, col| {
        let digits = word.trim_start_matches('$');
        if !digits.bytes().all(|character| character.is_ascii_digit()) { return None }
        let row = digits.parse::<u32>().ok().filter(|row| (1..=XLSX_MAX_ROW).contains(row))?;
        Some(Cell { sheet: None, row, col, absolute_row: word.starts_with('$'), absolute_col: true })
    };
    Some((row(first_word, 0)?, row(last_word, XLSX_MAX_COLUMN)?))
}

/// 🔎️ Parses one complete formula expression.
pub fn parse_formula(text: &str) -> Option<Expr> {
    parsed_formula(text, None).map(|(expression, _)| expression)
}

fn parsed_formula(text: &str, spills: Option<Vec<NotationSpan>>) -> Option<(Expr, Option<Vec<NotationSpan>>)> {
    let mut parser = Parser { chars: text.chars().collect(), at: 0, nesting: 0, operators: 0, spills };
    let expression = parser.expression()?;
    parser.skip();
    (parser.at == parser.chars.len()).then_some((expression, parser.spills))
}

/// 🏷️ Checks whether a defined-name expression has stable absolute references.
pub fn stable_defined_expression(expr: &Expr) -> bool {
    match expr {
        Expr::Cell(cell) => cell.sheet.is_some() && cell.absolute_row && cell.absolute_col,
        Expr::Range(first, last) => first.sheet.is_some() && first.absolute_row && first.absolute_col && last.absolute_row && last.absolute_col,
        Expr::SheetSpan { first, last, .. } => first.absolute_row && first.absolute_col && last.absolute_row && last.absolute_col,
        Expr::Neg(inner) | Expr::Percent(inner) => stable_defined_expression(inner),
        Expr::Binary(_, left, right) | Expr::Compare(_, left, right) => stable_defined_expression(left) && stable_defined_expression(right),
        Expr::Call(_, arguments) => arguments.iter().flatten().all(stable_defined_expression),
        Expr::Invoke(callee, arguments) => stable_defined_expression(callee) && arguments.iter().flatten().all(stable_defined_expression),
        _ => true,
    }
}
