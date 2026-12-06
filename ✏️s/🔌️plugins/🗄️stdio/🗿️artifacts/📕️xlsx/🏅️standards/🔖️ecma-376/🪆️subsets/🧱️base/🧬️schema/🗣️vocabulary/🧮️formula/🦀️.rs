//! 🧮️ Parsed SpreadsheetML scalar and array expression syntax.

use super::{column_index, XLSX_MAX_COLUMN, XLSX_MAX_ROW};

#[path = "🔎️content/🦀️.rs"]
pub mod content;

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

/// 🧮️ Parsed formula expression.
#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    Num(f64),
    Str(String),
    Bool(bool),
    Error(&'static str),
    Cell(Cell),
    Range(Cell, Cell),
    SheetSpan { first_sheet: String, last_sheet: String, first: Cell, last: Cell },
    Name(String),
    Neg(Box<Expr>),
    Percent(Box<Expr>),
    Binary(char, Box<Expr>, Box<Expr>),
    Compare(&'static str, Box<Expr>, Box<Expr>),
    Call(String, Vec<Option<Expr>>),
}

/// 🚨️ Spreadsheet error literals supported by the calculator.
pub const ERROR_LITERALS: [&str; 7] = ["#DIV/0!", "#N/A", "#NAME?", "#NULL!", "#NUM!", "#REF!", "#VALUE!"];

struct Parser {
    chars: Vec<char>,
    at: usize,
}

impl Parser {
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
            left = Expr::Compare(operator, Box::new(left), Box::new(right));
        }
    }

    fn concatenation(&mut self) -> Option<Expr> {
        let mut left = self.additive()?;
        while self.eat("&") {
            left = Expr::Binary('&', Box::new(left), Box::new(self.additive()?));
        }
        Some(left)
    }

    fn additive(&mut self) -> Option<Expr> {
        let mut left = self.multiplicative()?;
        loop {
            let operator = if self.eat("+") { '+' } else if self.eat("-") { '-' } else { return Some(left) };
            left = Expr::Binary(operator, Box::new(left), Box::new(self.multiplicative()?));
        }
    }

    fn multiplicative(&mut self) -> Option<Expr> {
        let mut left = self.power()?;
        loop {
            let operator = if self.eat("*") { '*' } else if self.eat("/") { '/' } else { return Some(left) };
            left = Expr::Binary(operator, Box::new(left), Box::new(self.power()?));
        }
    }

    fn power(&mut self) -> Option<Expr> {
        let mut left = self.prefix()?;
        while self.eat("^") {
            left = Expr::Binary('^', Box::new(left), Box::new(self.prefix()?));
        }
        Some(left)
    }

    fn prefix(&mut self) -> Option<Expr> {
        if self.eat("-") {
            return Some(Expr::Neg(Box::new(self.prefix()?)));
        }
        if self.eat("+") {
            return self.prefix();
        }
        let mut operand = self.primary()?;
        while self.eat("%") {
            operand = Expr::Percent(Box::new(operand));
        }
        Some(operand)
    }

    fn primary(&mut self) -> Option<Expr> {
        self.skip();
        match self.peek()? {
            '(' => {
                self.at += 1;
                let inner = self.expression()?;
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
                self.arguments().map(|arguments| Expr::Call(word.to_ascii_uppercase(), arguments))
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

    fn arguments(&mut self) -> Option<Vec<Option<Expr>>> {
        let mut arguments = Vec::new();
        if self.eat(")") {
            return Some(arguments);
        }
        loop {
            self.skip();
            arguments.push(if matches!(self.peek(), Some(',' | ')')) { None } else { Some(self.expression()?) });
            if self.eat(")") {
                return Some(arguments);
            }
            if !self.eat(",") {
                return None;
            }
        }
    }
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
    let mut parser = Parser { chars: text.chars().collect(), at: 0 };
    let expression = parser.expression()?;
    parser.skip();
    (parser.at == parser.chars.len()).then_some(expression)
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
        _ => true,
    }
}
