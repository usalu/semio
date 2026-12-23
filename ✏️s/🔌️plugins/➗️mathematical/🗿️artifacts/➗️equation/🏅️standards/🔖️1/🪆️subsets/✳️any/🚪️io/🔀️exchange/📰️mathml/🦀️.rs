//! 📰️ The presentation MathML subset of the expression tree, parsed and written through the stdio xml codec.
//!
//! @see https://www.w3.org/TR/MathML3/chapter3.html

use crate::exchange::expression::{fraction, number, parse_tokens, symbol_parts, ExpressionError, Parsed, Term, Token, GREEK, MAXIMUM_DEPTH};
use semio_s_artifact_stdio_xml::schema::snapshot::{XmlAttr, XmlDeclaration, XmlDocument, XmlNode, XmlQuote};
use semio_s_artifact_stdio_xml::{XmlSnapshot, STDIO_XML_DOCUMENT_SCHEMA};

const NAMESPACE: &str = "http://www.w3.org/1998/Math/MathML";

//#region 🖨️Writer
fn element(name: &str, children: Vec<XmlNode>) -> XmlNode {
    XmlNode::Element { name: name.into(), attrs: Vec::new(), children }
}

fn leaf(name: &str, text: impl Into<String>) -> XmlNode {
    element(name, vec![XmlNode::Text { text: text.into() }])
}

fn row(mut children: Vec<XmlNode>) -> XmlNode {
    if children.len() == 1 {
        children.remove(0)
    } else {
        element("mrow", children)
    }
}

/// 🖨️ The `<math>` document of `term`.
pub fn write(term: &Term) -> Result<Vec<u8>, ExpressionError> {
    let root = XmlNode::Element {
        name: "math".into(),
        attrs: vec![XmlAttr { name: "xmlns".into(), value: NAMESPACE.into() }, XmlAttr { name: "display".into(), value: "block".into() }],
        children: vec![row(expression(term)?)],
    };
    let declaration = XmlDeclaration { version: "1.0".into(), encoding: Some("UTF-8".into()), standalone: None, quote: XmlQuote::Double };
    let snapshot = XmlSnapshot { schema: STDIO_XML_DOCUMENT_SCHEMA.into(), doc: XmlDocument { root: Some(root), declaration: Some(declaration), ..XmlDocument::default() } };
    snapshot.export_utf8().map_err(ExpressionError::new)
}

fn parenthesized(term: &Term) -> Result<XmlNode, ExpressionError> {
    let mut children = vec![leaf("mo", "(")];
    children.extend(expression(term)?);
    children.push(leaf("mo", ")"));
    Ok(element("mrow", children))
}

fn chain(factors: &[Term]) -> Result<Vec<XmlNode>, ExpressionError> {
    let mut out = Vec::new();
    for (index, factor) in factors.iter().enumerate() {
        if index > 0 {
            out.push(leaf("mo", if matches!(factor, Term::Integer(_) | Term::Rational(..)) { "⋅" } else { "\u{2062}" }));
        }
        out.push(if matches!(factor, Term::Add(_) | Term::Mul(_)) || factor.is_negative_number() { parenthesized(factor)? } else { atom(factor)? });
    }
    Ok(out)
}

fn expression(term: &Term) -> Result<Vec<XmlNode>, ExpressionError> {
    Ok(match term {
        Term::Add(terms) if !terms.is_empty() => {
            let mut out = Vec::new();
            for (index, term) in terms.iter().enumerate() {
                match term.negated_chain() {
                    Some(factors) => {
                        out.push(leaf("mo", "−"));
                        out.push(row(chain(&factors)?));
                    }
                    None => {
                        if index > 0 {
                            out.push(leaf("mo", "+"));
                        }
                        out.push(if matches!(term, Term::Add(_)) { parenthesized(term)? } else { row(expression(term)?) });
                    }
                }
            }
            out
        }
        Term::Add(_) => vec![leaf("mn", "0")],
        _ => match term.negated_chain() {
            Some(factors) => vec![leaf("mo", "−"), row(chain(&factors)?)],
            None => match term {
                Term::Mul(factors) if factors.is_empty() => vec![leaf("mn", "1")],
                Term::Mul(factors) => chain(factors)?,
                _ => vec![atom(term)?],
            },
        },
    })
}

fn atom(term: &Term) -> Result<XmlNode, ExpressionError> {
    Ok(match term {
        Term::Integer(value) => match value.strip_prefix('-') {
            Some(digits) => element("mrow", vec![leaf("mo", "−"), leaf("mn", digits)]),
            None => leaf("mn", value.as_str()),
        },
        Term::Rational(numer, denom) => {
            let (negative, digits) = numer.strip_prefix('-').map_or((false, numer.as_str()), |rest| (true, rest));
            let fraction = element("mfrac", vec![leaf("mn", digits), leaf("mn", denom.as_str())]);
            if negative {
                element("mrow", vec![leaf("mo", "−"), fraction])
            } else {
                fraction
            }
        }
        Term::Symbol(name) => {
            let (base, subscript) = symbol_parts(name)?;
            let letter = GREEK.iter().find(|(word, _)| *word == base).map_or_else(|| base.to_string(), |(_, letter)| letter.to_string());
            let identifier = leaf("mi", letter);
            match subscript {
                Some(subscript) => element("msub", vec![identifier, leaf(if subscript.bytes().all(|byte| byte.is_ascii_digit()) { "mn" } else { "mi" }, subscript)]),
                None => identifier,
            }
        }
        Term::Pow(base, exponent) => {
            let grouped = matches!(**base, Term::Add(_) | Term::Mul(_) | Term::Pow(..) | Term::Rational(..)) || base.is_negative_number();
            element("msup", vec![if grouped { parenthesized(base)? } else { atom(base)? }, row(expression(exponent)?)])
        }
        Term::Add(_) | Term::Mul(_) => parenthesized(term)?,
    })
}
//#endregion 🖨️Writer

//#region 📖️Reader
fn local(name: &str) -> &str {
    name.rsplit(':').next().unwrap_or(name)
}

fn elements(children: &[XmlNode]) -> impl Iterator<Item = (&str, &[XmlNode])> {
    children.iter().filter_map(|child| match child {
        XmlNode::Element { name, children, .. } => Some((local(name), children.as_slice())),
        _ => None,
    })
}

fn text(children: &[XmlNode]) -> String {
    children.iter().filter_map(|child| match child {
        XmlNode::Text { text } | XmlNode::CData { text } => Some(text.as_str()),
        _ => None,
    }).collect::<String>().trim().to_string()
}

/// 📖️ Reads the expression of the first `<math>` element of an XML document.
pub fn read(bytes: &[u8]) -> Result<Parsed, ExpressionError> {
    let snapshot = XmlSnapshot::import_utf8(bytes).map_err(|error| ExpressionError::new(format!("not well-formed XML: {error}")))?;
    let Some(XmlNode::Element { name, children, .. }) = &snapshot.doc.root else { return Err(ExpressionError::new("the XML document has no root element")) };
    let math = if local(name) == "math" { children.as_slice() } else { find_math(children, 0).ok_or_else(|| ExpressionError::new("the XML document holds no <math> element"))? };
    let mut tokens = Vec::new();
    for (name, children) in elements(math) {
        read_element(name, children, &mut tokens, 0)?;
    }
    parse_tokens(&tokens)
}

fn find_math(children: &[XmlNode], depth: usize) -> Option<&[XmlNode]> {
    if depth > MAXIMUM_DEPTH {
        return None;
    }
    elements(children).find_map(|(name, inner)| if name == "math" { Some(inner) } else { find_math(inner, depth + 1) })
}

fn operand(parts: &[(&str, &[XmlNode])], index: usize, depth: usize) -> Result<Term, ExpressionError> {
    let (name, children) = parts.get(index).ok_or_else(|| ExpressionError::new("a MathML layout element is missing a child"))?;
    let mut tokens = Vec::new();
    read_element(name, children, &mut tokens, depth + 1)?;
    let parsed = parse_tokens(&tokens)?;
    if parsed.dropped_equals_zero {
        return Err(ExpressionError::new("a relation cannot appear inside a layout element"));
    }
    Ok(parsed.term)
}

fn read_element(name: &str, children: &[XmlNode], tokens: &mut Vec<Token>, depth: usize) -> Result<(), ExpressionError> {
    if depth > MAXIMUM_DEPTH {
        return Err(ExpressionError::new("expression is nested too deeply"));
    }
    let parts: Vec<(&str, &[XmlNode])> = elements(children).collect();
    let exactly = |count: usize| if parts.len() == count { Ok(()) } else { Err(ExpressionError::new(format!("<{name}> needs {count} children"))) };
    match name {
        "mn" => tokens.push(Token::Number(number(&text(children))?)),
        "mi" => {
            let word = text(children);
            let word = GREEK.iter().find(|(_, letter)| word.chars().eq([*letter])).map_or(word.clone(), |(greek, _)| greek.to_string());
            symbol_parts(&word)?;
            tokens.push(Token::Operand(Term::Symbol(word)));
        }
        "mo" => tokens.push(match text(children).as_str() {
            "+" => Token::Plus,
            "-" | "−" => Token::Minus,
            "*" | "×" | "⋅" | "·" | "\u{2062}" => Token::Times,
            "/" | "÷" | "∕" => Token::Divide,
            "(" | "[" => Token::Open,
            ")" | "]" => Token::Close,
            "=" => Token::Equals,
            other => return Err(ExpressionError::new(format!("unsupported MathML operator '{other}'"))),
        }),
        "mrow" | "mstyle" | "mpadded" => {
            for (name, children) in parts {
                read_element(name, children, tokens, depth + 1)?;
            }
        }
        "semantics" => {
            let (name, children) = parts.first().ok_or_else(|| ExpressionError::new("<semantics> is empty"))?;
            read_element(name, children, tokens, depth + 1)?;
        }
        "mspace" => {}
        "mfenced" => {
            tokens.push(Token::Open);
            for (name, children) in parts {
                read_element(name, children, tokens, depth + 1)?;
            }
            tokens.push(Token::Close);
        }
        "mfrac" => {
            exactly(2)?;
            tokens.push(fraction(operand(&parts, 0, depth)?, operand(&parts, 1, depth)?)?);
        }
        "msup" => {
            exactly(2)?;
            tokens.push(Token::Operand(Term::Pow(Box::new(operand(&parts, 0, depth)?), Box::new(operand(&parts, 1, depth)?))));
        }
        "msub" => {
            exactly(2)?;
            let Term::Symbol(base) = operand(&parts, 0, depth)? else { return Err(ExpressionError::new("only a symbol can carry a subscript")) };
            let (index, value) = parts[1];
            if index != "mn" && index != "mi" {
                return Err(ExpressionError::new("a subscript must be a single number or letter"));
            }
            let name = format!("{base}_{}", text(value));
            symbol_parts(&name)?;
            tokens.push(Token::Operand(Term::Symbol(name)));
        }
        "msqrt" => {
            let mut inner = Vec::new();
            for (name, children) in parts {
                read_element(name, children, &mut inner, depth + 1)?;
            }
            tokens.push(Token::Operand(Term::Pow(Box::new(parse_tokens(&inner)?.term), Box::new(Term::Rational("1".into(), "2".into())))));
        }
        "mroot" => {
            exactly(2)?;
            let Term::Integer(degree) = operand(&parts, 1, depth)? else { return Err(ExpressionError::new("the degree of a root must be a whole number")) };
            tokens.push(Token::Operand(Term::Pow(Box::new(operand(&parts, 0, depth)?), Box::new(Term::Rational("1".into(), degree)))));
        }
        other => return Err(ExpressionError::new(format!("unsupported MathML element <{other}>"))),
    }
    Ok(())
}
//#endregion 📖️Reader
