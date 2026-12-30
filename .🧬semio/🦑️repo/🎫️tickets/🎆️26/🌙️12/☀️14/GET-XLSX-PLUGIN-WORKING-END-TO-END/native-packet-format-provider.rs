//! 🧪️ Fixture-only format provider for the native parser probe.

use super::{clipboard, ClipboardError, Lexer, Token, invalid, MAX_CELLS};

pub struct FormatPackage { pub date1904: bool, pub indices: Vec<Vec<u32>> }

fn matrix<T>(input: &mut Lexer<'_>, mut item: impl FnMut(Token) -> Result<T, ClipboardError>) -> Result<Vec<Vec<T>>, ClipboardError> {
    clipboard::expect(input, Token::ArrayStart)?;
    let mut result: Vec<Vec<T>> = Vec::new();
    let mut count = 0usize;
    clipboard::entries(input, Token::ArrayEnd, |input, first| {
        if first != Token::ArrayStart { return Err(invalid("fixture format row")); }
        let width = result.first().map(Vec::len);
        let mut row = Vec::new();
        clipboard::entries(input, Token::ArrayEnd, |_input, value| {
            if count == MAX_CELLS || width == Some(row.len()) { return Err(invalid("fixture format size")); }
            row.push(item(value)?);
            count += 1;
            Ok(())
        })?;
        if row.is_empty() || width.is_some_and(|width| width != row.len()) { return Err(invalid("fixture format shape")); }
        result.push(row);
        Ok(())
    })?;
    if result.is_empty() { return Err(invalid("fixture format empty")); }
    Ok(result)
}

pub fn decode_from(input: &mut Lexer<'_>, first: Token) -> Result<FormatPackage, ClipboardError> {
    if first != Token::ObjectStart { return Err(invalid("fixture format object")); }
    let (mut version, mut styles, mut theme, mut date, mut indices, mut explicit) = (None, None, None, None, None, None);
    clipboard::entries(input, Token::ObjectEnd, |input, first| {
        match clipboard::member(input, first)?.as_str() {
            "version" if version.is_none() => version = Some(clipboard::coordinate(input, 2..=2, "fixture version")?),
            "styleSheet" if styles.is_none() => styles = Some(match clipboard::take(input)? { Token::Null => None, token => Some(clipboard::string(token)?) }),
            "theme" if theme.is_none() => theme = Some(match clipboard::take(input)? { Token::Null => None, token => Some(clipboard::string(token)?) }),
            "date1904" if date.is_none() => date = Some(match clipboard::take(input)? { Token::True => true, Token::False => false, _ => return Err(invalid("fixture epoch")) }),
            "indices" if indices.is_none() => indices = Some(matrix(input, |token| match token { Token::Number(value) => value.as_u64().and_then(|value| u32::try_from(value).ok()).ok_or_else(|| invalid("fixture index")), _ => Err(invalid("fixture index")) })?),
            "explicit" if explicit.is_none() => explicit = Some(matrix(input, |token| match token { Token::True => Ok(true), Token::False => Ok(false), _ => Err(invalid("fixture explicit")) })?),
            _ => return Err(invalid("fixture format member")),
        }
        Ok(())
    })?;
    let (Some(2), Some(styles), Some(_), Some(date1904), Some(indices), Some(explicit)) = (version, styles, theme, date, indices, explicit) else { return Err(invalid("fixture format required")); };
    if explicit.len() != indices.len() || explicit.iter().zip(&indices).any(|(a, b)| a.len() != b.len()) { return Err(invalid("fixture custody shape")); }
    let count = match styles {
        None => 1,
        Some(xml) => {
            let records = xml.split_once("<cellXfs").and_then(|(_, tail)| tail.split_once("</cellXfs>")).map(|(records, _)| records).ok_or_else(|| invalid("fixture cellXfs"))?;
            records.match_indices("<xf ").count()
        }
    };
    if count == 0 || indices.iter().flatten().any(|index| *index as usize >= count) { return Err(invalid("fixture style index")); }
    Ok(FormatPackage { date1904, indices })
}
