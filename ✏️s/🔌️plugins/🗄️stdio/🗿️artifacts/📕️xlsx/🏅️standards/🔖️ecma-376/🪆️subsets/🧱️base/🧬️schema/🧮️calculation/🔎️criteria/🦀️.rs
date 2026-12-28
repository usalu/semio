//! 🔎️ Spreadsheet comparison criteria and wildcard matching.

use super::{parse_number, Eval, Fail, Val, ERROR_LITERALS};
use std::borrow::Cow;
use std::cmp::Ordering;

mod aggregates;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Comparison {
    Equal,
    Unequal,
    Less,
    LessOrEqual,
    Greater,
    GreaterOrEqual,
}

impl Comparison {
    fn accepts(self, order: Ordering) -> bool {
        match self {
            Self::Equal => order == Ordering::Equal,
            Self::Unequal => order != Ordering::Equal,
            Self::Less => order == Ordering::Less,
            Self::LessOrEqual => order != Ordering::Greater,
            Self::Greater => order == Ordering::Greater,
            Self::GreaterOrEqual => order != Ordering::Less,
        }
    }

    fn equality(self) -> bool {
        matches!(self, Self::Equal | Self::Unequal)
    }
}

enum CriterionValue {
    Blank,
    Number(f64),
    Bool(bool),
    Error(&'static str),
    Text(String),
    Pattern(Vec<Token>),
}

pub(super) struct Criterion {
    comparison: Comparison,
    operand: CriterionValue,
}

impl Criterion {
    pub(super) fn from_value(value: Val) -> Eval<Self> {
        use Comparison as C;
        let (comparison, operand) = match value {
            Val::Num(value) => (C::Equal, CriterionValue::Number(value)),
            Val::Bool(value) => (C::Equal, CriterionValue::Bool(value)),
            Val::Empty => (C::Equal, CriterionValue::Number(0.0)),
            Val::Text(value) => {
                if value.chars().take(256).count() > 255 {
                    return Err(Fail::Unsupported);
                }
                let (comparison, text) = [("<>", C::Unequal), ("<=", C::LessOrEqual), (">=", C::GreaterOrEqual), ("=", C::Equal), ("<", C::Less), (">", C::Greater)]
                    .into_iter()
                    .find_map(|(prefix, comparison)| value.strip_prefix(prefix).map(|text| (comparison, text)))
                    .unwrap_or((C::Equal, &value));
                let operand = match text {
                    "" if comparison.equality() => CriterionValue::Blank,
                    "" => return Err(Fail::Unsupported),
                    _ if text.eq_ignore_ascii_case("TRUE") => CriterionValue::Bool(true),
                    _ if text.eq_ignore_ascii_case("FALSE") => CriterionValue::Bool(false),
                    _ => {
                        if let Some(number) = parse_number(text) {
                            CriterionValue::Number(number)
                        } else if let Some(error) = ERROR_LITERALS.iter().copied().find(|code| text.eq_ignore_ascii_case(code)) {
                            CriterionValue::Error(error)
                        } else if comparison.equality() && text.contains(['*', '?', '~']) {
                            CriterionValue::Pattern(tokens(text))
                        } else {
                            CriterionValue::Text(text.to_lowercase())
                        }
                    }
                };
                (comparison, operand)
            }
        };
        Ok(Self { comparison, operand })
    }

    pub(super) fn includes_blank_cell(&self) -> bool {
        matches!(self.operand, CriterionValue::Blank) && self.comparison == Comparison::Equal
    }

    pub(super) fn matches(&self, value: Eval<Val>) -> Eval<bool> {
        let comparison = self.comparison;
        let order = match value {
            Err(Fail::Excel(value)) => match self.operand {
                CriterionValue::Error(criterion) if comparison.equality() => return Ok(comparison.accepts(value.cmp(criterion))),
                CriterionValue::Blank => return Ok(comparison == Comparison::Unequal),
                _ => return Ok(false),
            },
            Err(failure) => return Err(failure),
            Ok(Val::Empty) => return Ok(self.includes_blank_cell()),
            Ok(value) => match (&self.operand, value) {
                (CriterionValue::Blank, Val::Text(value)) => return Ok(comparison.accepts(if value.is_empty() { Ordering::Equal } else { Ordering::Greater })),
                (CriterionValue::Blank, _) => return Ok(comparison == Comparison::Unequal),
                (CriterionValue::Number(criterion), Val::Num(value)) => value.partial_cmp(criterion),
                (CriterionValue::Number(criterion), Val::Text(value)) if comparison.equality() => parse_number(&value).and_then(|value| value.partial_cmp(criterion)),
                (CriterionValue::Bool(criterion), Val::Bool(value)) if comparison.equality() => Some(value.cmp(criterion)),
                (CriterionValue::Text(criterion), Val::Text(value)) => Some(if value.is_ascii() {
                    value.bytes().map(|byte| byte.to_ascii_lowercase()).cmp(criterion.bytes())
                } else {
                    value.to_lowercase().cmp(criterion)
                }),
                (CriterionValue::Pattern(pattern), Val::Text(value)) => {
                    let matched = wildcard_matches(pattern, &value);
                    return Ok(matched == (comparison == Comparison::Equal));
                }
                (CriterionValue::Pattern(_), _) => return Ok(false),
                _ => None,
            },
        };
        Ok(order.map_or(comparison == Comparison::Unequal, |order| comparison.accepts(order)))
    }
}

#[derive(Clone, Copy)]
pub(super) enum Token {
    Literal(char),
    One,
    Many,
}

pub(super) fn tokens(value: &str) -> Vec<Token> {
    let lowercase = value.to_lowercase();
    let mut chars = lowercase.chars().peekable();
    let mut pattern = Vec::new();
    while let Some(character) = chars.next() {
        let token = match character {
            '~' if matches!(chars.peek(), Some('*' | '?' | '~')) => Token::Literal(chars.next().expect("checked escaped wildcard")),
            '?' => Token::One,
            '*' if matches!(pattern.last(), Some(Token::Many)) => continue,
            '*' => Token::Many,
            literal => Token::Literal(literal),
        };
        pattern.push(token);
    }
    pattern
}

pub(super) fn wildcard_matches(pattern: &[Token], value: &str) -> bool {
    let value = if value.is_ascii() { Cow::Borrowed(value) } else { Cow::Owned(value.to_lowercase()) };
    let mut token = 0;
    let mut offset = 0;
    let mut star = None;
    while let Some(character) = value[offset..].chars().next() {
        match pattern.get(token) {
            Some(Token::Many) => {
                token += 1;
                star = Some((token, offset));
            }
            Some(Token::One) => {
                offset += character.len_utf8();
                token += 1;
            }
            Some(Token::Literal(literal)) if character.eq_ignore_ascii_case(literal) => {
                offset += character.len_utf8();
                token += 1;
            }
            _ => {
                let Some((resume, previous)) = star else {
                    return false;
                };
                let Some(next) = value[previous..].chars().next() else {
                    return false;
                };
                offset = previous + next.len_utf8();
                token = resume;
                star = Some((resume, offset));
            }
        }
    }
    pattern[token..].iter().all(|token| matches!(token, Token::Many))
}
