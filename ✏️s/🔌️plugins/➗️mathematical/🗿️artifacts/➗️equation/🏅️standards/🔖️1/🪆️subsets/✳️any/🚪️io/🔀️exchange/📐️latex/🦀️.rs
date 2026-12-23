//! 📐️ The LaTeX subset of the expression tree: sums, products, powers, `\frac`, `\sqrt`, Greek letters, subscripts and
//! `\mathrm` names. Everything else is refused by name.

use crate::exchange::expression::{fraction, number, parse_tokens, symbol_parts, ExpressionError, Parsed, Term, Token, GREEK, MAXIMUM_DEPTH};

//#region 🖨️Writer
/// 🖨️ The LaTeX of `term`.
pub fn write(term: &Term) -> Result<String, ExpressionError> {
    match term {
        Term::Add(terms) if !terms.is_empty() => {
            let mut out = String::new();
            for (index, term) in terms.iter().enumerate() {
                match term.negated_chain() {
                    Some(chain) => {
                        out.push_str(if index == 0 { "-" } else { " - " });
                        out.push_str(&write_chain(&chain)?);
                    }
                    None => {
                        if index > 0 {
                            out.push_str(" + ");
                        }
                        out.push_str(&if matches!(term, Term::Add(_)) { group(term)? } else { write(term)? });
                    }
                }
            }
            Ok(out)
        }
        Term::Add(_) => Ok("0".into()),
        _ => match term.negated_chain() {
            Some(chain) => Ok(format!("-{}", write_chain(&chain)?)),
            None => match term {
                Term::Mul(factors) if factors.is_empty() => Ok("1".into()),
                Term::Mul(factors) => write_chain(factors),
                _ => atom(term),
            },
        },
    }
}

fn group(term: &Term) -> Result<String, ExpressionError> {
    Ok(format!("\\left({}\\right)", write(term)?))
}

fn write_chain(factors: &[Term]) -> Result<String, ExpressionError> {
    let mut out = String::new();
    for (index, factor) in factors.iter().enumerate() {
        let written = if matches!(factor, Term::Add(_) | Term::Mul(_)) || factor.is_negative_number() { group(factor)? } else { atom(factor)? };
        if index > 0 {
            out.push_str(if written.starts_with(|first: char| first.is_ascii_digit()) || matches!(factor, Term::Rational(..)) { " \\cdot " } else { " " });
        }
        out.push_str(&written);
    }
    Ok(out)
}

fn atom(term: &Term) -> Result<String, ExpressionError> {
    Ok(match term {
        Term::Integer(value) => value.clone(),
        Term::Rational(numer, denom) => {
            let (sign, numer) = numer.strip_prefix('-').map_or(("", numer.as_str()), |rest| ("-", rest));
            format!("{sign}\\frac{{{numer}}}{{{denom}}}")
        }
        Term::Symbol(name) => symbol(name)?,
        Term::Pow(base, exponent) => {
            let grouped = matches!(**base, Term::Add(_) | Term::Mul(_) | Term::Pow(..) | Term::Rational(..)) || base.is_negative_number();
            let base = if grouped { group(base)? } else { atom(base)? };
            format!("{base}^{{{}}}", write(exponent)?)
        }
        Term::Add(_) | Term::Mul(_) => group(term)?,
    })
}

fn symbol(name: &str) -> Result<String, ExpressionError> {
    let (base, subscript) = symbol_parts(name)?;
    let written = if base.len() == 1 && base.is_ascii() {
        base.to_string()
    } else if let Some((word, _)) = GREEK.iter().find(|(word, letter)| *word == base || base.chars().eq([*letter])) {
        format!("\\{word}")
    } else {
        format!("\\mathrm{{{base}}}")
    };
    Ok(match subscript {
        Some(subscript) => format!("{written}_{{{subscript}}}"),
        None => written,
    })
}
//#endregion 🖨️Writer

//#region 📖️Reader
/// 📖️ Reads one LaTeX expression, with or without math delimiters.
pub fn read(source: &str) -> Result<Parsed, ExpressionError> {
    let mut text = source.trim();
    for (open, close) in [("$$", "$$"), ("$", "$"), ("\\[", "\\]"), ("\\(", "\\)"), ("\\begin{equation}", "\\end{equation}"), ("\\begin{equation*}", "\\end{equation*}")] {
        if let Some(inner) = text.strip_prefix(open).and_then(|rest| rest.strip_suffix(close)) {
            text = inner.trim();
            break;
        }
    }
    let characters: Vec<char> = text.chars().collect();
    parse_tokens(&Lexer { characters: &characters, at: 0, depth: 0 }.tokens()?)
}

struct Lexer<'a> {
    characters: &'a [char],
    at: usize,
    depth: usize,
}

impl Lexer<'_> {
    fn peek(&self) -> Option<char> {
        self.characters.get(self.at).copied()
    }

    fn skip_space(&mut self) {
        loop {
            if self.peek().is_some_and(|next| next.is_whitespace() || next == '~' || next == '&') {
                self.at += 1;
            } else if self.peek() == Some('\\') && self.characters.get(self.at + 1).is_some_and(|next| matches!(next, ',' | ';' | ':' | '!' | ' ')) {
                self.at += 2;
            } else {
                return;
            }
        }
    }

    fn command(&mut self) -> String {
        let start = self.at;
        while self.peek().is_some_and(|next| next.is_ascii_alphabetic()) {
            self.at += 1;
        }
        self.characters[start..self.at].iter().collect()
    }

    fn balanced(&mut self, open: char, close: char) -> Result<Vec<char>, ExpressionError> {
        self.skip_space();
        if self.peek() != Some(open) {
            return Err(ExpressionError::new(format!("expected '{open}'")));
        }
        self.at += 1;
        let start = self.at;
        let mut depth = 1;
        while let Some(next) = self.peek() {
            if next == open {
                depth += 1;
            } else if next == close {
                depth -= 1;
                if depth == 0 {
                    let inner = self.characters[start..self.at].to_vec();
                    self.at += 1;
                    return Ok(inner);
                }
            }
            self.at += 1;
        }
        Err(ExpressionError::new(format!("missing '{close}'")))
    }

    fn nested(&self, inner: &[char]) -> Result<Term, ExpressionError> {
        if self.depth >= MAXIMUM_DEPTH {
            return Err(ExpressionError::new("expression is nested too deeply"));
        }
        let parsed = parse_tokens(&Lexer { characters: inner, at: 0, depth: self.depth + 1 }.tokens()?)?;
        if parsed.dropped_equals_zero {
            return Err(ExpressionError::new("a relation cannot appear inside a group"));
        }
        Ok(parsed.term)
    }

    /// 🧩️ A braced group, or the single character or command LaTeX takes as an argument without braces.
    fn argument(&mut self) -> Result<Token, ExpressionError> {
        self.skip_space();
        match self.peek() {
            Some('{') => {
                let inner = self.balanced('{', '}')?;
                Ok(Token::Operand(self.nested(&inner)?))
            }
            Some('\\') => {
                let mut tokens = Vec::new();
                self.next_token(&mut tokens)?;
                tokens.pop().ok_or_else(|| ExpressionError::new("missing argument"))
            }
            Some(next) if next.is_alphanumeric() => {
                self.at += 1;
                Ok(if next.is_ascii_digit() { Token::Number(Term::Integer(next.to_string())) } else { Token::Operand(Term::Symbol(next.to_string())) })
            }
            _ => Err(ExpressionError::new("missing argument")),
        }
    }

    fn group_term(&mut self) -> Result<Term, ExpressionError> {
        match self.argument()? {
            Token::Number(term) | Token::Operand(term) => Ok(term),
            token => Err(ExpressionError::new(format!("unexpected {token:?} as an argument"))),
        }
    }

    fn subscripted(&mut self, base: String) -> Result<Token, ExpressionError> {
        self.skip_space();
        if self.peek() != Some('_') {
            return Ok(Token::Operand(Term::Symbol(base)));
        }
        self.at += 1;
        self.skip_space();
        let subscript: String = if self.peek() == Some('{') {
            self.balanced('{', '}')?.into_iter().collect()
        } else {
            let next = self.peek().ok_or_else(|| ExpressionError::new("missing subscript"))?;
            self.at += 1;
            next.to_string()
        };
        let name = format!("{base}_{}", subscript.trim());
        symbol_parts(&name)?;
        Ok(Token::Operand(Term::Symbol(name)))
    }

    fn tokens(mut self) -> Result<Vec<Token>, ExpressionError> {
        let mut tokens = Vec::new();
        loop {
            self.skip_space();
            if self.peek().is_none() {
                return Ok(tokens);
            }
            self.next_token(&mut tokens)?;
        }
    }

    fn next_token(&mut self, tokens: &mut Vec<Token>) -> Result<(), ExpressionError> {
        let next = self.peek().ok_or_else(|| ExpressionError::new("the expression ends too early"))?;
        self.at += 1;
        let token = match next {
            '0'..='9' => {
                let start = self.at - 1;
                while self.peek().is_some_and(|next| next.is_ascii_digit() || next == '.') {
                    self.at += 1;
                }
                Token::Number(number(&self.characters[start..self.at].iter().collect::<String>())?)
            }
            '+' => Token::Plus,
            '-' | '−' => Token::Minus,
            '*' | '·' | '⋅' | '×' => Token::Times,
            '/' => Token::Divide,
            '(' | '[' => Token::Open,
            ')' | ']' => Token::Close,
            '=' => Token::Equals,
            '{' => {
                self.at -= 1;
                let inner = self.balanced('{', '}')?;
                Token::Operand(self.nested(&inner)?)
            }
            '^' => {
                tokens.push(Token::Caret);
                let argument = self.argument()?;
                if matches!(argument, Token::Number(_)) && self.peek().is_some_and(|next| next.is_ascii_digit() || next == '.') {
                    return Err(ExpressionError::new("group a multi-digit exponent with braces"));
                }
                argument
            }
            '\\' => return self.command_token(tokens),
            letter if letter.is_alphabetic() => self.subscripted(letter.to_string())?,
            other => return Err(ExpressionError::new(format!("unsupported character '{other}'"))),
        };
        tokens.push(token);
        Ok(())
    }

    fn command_token(&mut self, tokens: &mut Vec<Token>) -> Result<(), ExpressionError> {
        if matches!(self.peek(), Some('{') | Some('}')) {
            tokens.push(if self.peek() == Some('{') { Token::Open } else { Token::Close });
            self.at += 1;
            return Ok(());
        }
        let name = self.command();
        let token = match name.as_str() {
            "left" | "right" => return Ok(()),
            "cdot" | "times" | "ast" => Token::Times,
            "div" => Token::Divide,
            "frac" | "dfrac" | "tfrac" => {
                let numer = self.group_term()?;
                let denom = self.group_term()?;
                fraction(numer, denom)?
            }
            "sqrt" => {
                self.skip_space();
                let degree = if self.peek() == Some('[') {
                    let inner = self.balanced('[', ']')?;
                    self.nested(&inner)?
                } else {
                    Term::Integer("2".into())
                };
                let Term::Integer(degree) = degree else { return Err(ExpressionError::new("the degree of a root must be a whole number")) };
                let radicand = self.group_term()?;
                Token::Operand(Term::Pow(Box::new(radicand), Box::new(Term::Rational("1".into(), degree))))
            }
            "mathrm" | "mathit" | "text" => {
                let word: String = self.balanced('{', '}')?.into_iter().collect();
                symbol_parts(word.trim())?;
                self.subscripted(word.trim().to_string())?
            }
            word => match GREEK.iter().find(|(greek, _)| *greek == word) {
                Some(_) => self.subscripted(word.to_string())?,
                None => return Err(ExpressionError::new(format!("unsupported LaTeX command '\\{word}'"))),
            },
        };
        tokens.push(token);
        Ok(())
    }
}
//#endregion 📖️Reader
