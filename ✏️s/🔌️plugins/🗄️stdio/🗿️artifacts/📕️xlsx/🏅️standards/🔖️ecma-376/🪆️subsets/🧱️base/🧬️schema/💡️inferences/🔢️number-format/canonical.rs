//! 🔢 Deterministic canonical SpreadsheetML number formatting.
use super::workbook::xlsx_date_from_serial;

/// 🔢 Formats supported canonical SpreadsheetML masks independently of UI locale.
pub fn format_canonical_number(value: f64, code: &str, date_1904: bool) -> Option<String> {
    if !value.is_finite() { return None; }
    if code.eq_ignore_ascii_case("general") { return Some(value.to_string()); }
    let mut parts = Vec::new();
    let mut quoted = false;
    let mut escaped = false;
    let mut start = 0;
    for (i, ch) in code.char_indices() {
        if escaped { escaped = false; continue; }
        if ch == '\\' { escaped = true; continue; }
        if ch == '"' { quoted = !quoted; }
        if ch == ';' && !quoted { parts.push(&code[start..i]); start = i + 1; }
    }
    if quoted || escaped { return None; }
    parts.push(&code[start..]);
    if parts.len() > 3 { return None; }
    let section = if value < 0.0 && parts.len() > 1 { parts[1] } else if value == 0.0 && parts.len() > 2 { parts[2] } else { parts[0] };
    let signed = if value < 0.0 && parts.len() > 1 { value.abs() } else { value };
    let mut tokens = Vec::new();
    let mut chars = section.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '"' {
            let mut closed = false;
            for c in chars.by_ref() { if c == '"' { closed = true; break; } tokens.push((c, false)); }
            if !closed { return None; }
        } else if ch == '\\' { tokens.push((chars.next()?, false)); }
        else { tokens.push((ch, true)); }
    }
    if tokens.iter().any(|(c, active)| *active && matches!(c.to_ascii_lowercase(), 'y' | 'm' | 'd' | 'h' | 's')) {
        return calendar(value, &tokens, date_1904);
    }
    numeric(signed, &tokens)
}

fn numeric(value: f64, tokens: &[(char, bool)]) -> Option<String> {
    let first = tokens.iter().position(|(c,a)| *a && matches!(c, '0'|'#'))?;
    let last = tokens.iter().rposition(|(c,a)| *a && matches!(c, '0'|'#'))?;
    if tokens[first..=last].iter().any(|(c,a)| !*a || !matches!(c,'0'|'#'|'.'|',')) { return None; }
    let mask: String = tokens[first..=last].iter().map(|(c,_)| *c).collect();
    let (whole, fraction) = mask.split_once('.').unwrap_or((&mask, ""));
    if fraction.contains('.') || fraction.contains(',') || whole.is_empty() || fraction.len() > 9 || (whole.contains(',') && whole != "#,##0") { return None; }
    if whole.chars().any(|c| !matches!(c,'0'|'#'|',')) || fraction.chars().any(|c| !matches!(c,'0'|'#')) { return None; }
    let percents = tokens.iter().filter(|(c,a)| *a && *c == '%').count();
    if percents > 1 || tokens.iter().enumerate().any(|(i,(c,a))| *a && (i < first || i > last) && !matches!(c,'%'|' '|'-'|'+'|'('|')'|'$')) { return None; }
    let scale = 10_f64.powi(fraction.len() as i32);
    let scaled = value.abs() * if percents == 1 { 100.0 } else { 1.0 } * scale;
    if !scaled.is_finite() || scaled > 9_000_000_000_000_000.0 { return None; }
    let rounded = (scaled + 0.5).floor() as u64;
    let factor = scale as u64;
    let min_whole = whole.chars().filter(|c| *c == '0').count();
    let mut digits = format!("{:0width$}", rounded / factor, width = min_whole);
    if whole.contains(',') {
        let mut grouped = String::new();
        for (i,c) in digits.chars().enumerate() { if i > 0 && (digits.len()-i)%3 == 0 { grouped.push(','); } grouped.push(c); }
        digits = grouped;
    }
    if !fraction.is_empty() {
        let mut tail = format!("{:0width$}", rounded % factor, width = fraction.len());
        while tail.ends_with('0') && fraction.as_bytes().get(tail.len()-1) == Some(&b'#') { tail.pop(); }
        if !tail.is_empty() { digits.push('.'); digits.push_str(&tail); }
    }
    let literal = |part: &[(char,bool)]| -> String { part.iter().map(|(c,_)| *c).collect() };
    let mut out = literal(&tokens[..first]);
    if value < 0.0 { out.insert(0, '-'); }
    out.push_str(&digits); out.push_str(&literal(&tokens[last+1..])); Some(out)
}

fn calendar(value: f64, tokens: &[(char, bool)], date_1904: bool) -> Option<String> {
    if !(0.0..3_000_001.0).contains(&value) { return None; }
    let seconds = (value * 86400.0 + 0.5).floor() as u64;
    let day = seconds / 86400;
    let (year, month, date) = xlsx_date_from_serial(day, date_1904)?;
    let mut out = String::new(); let mut i = 0; let mut previous = None;
    while i < tokens.len() {
        let (ch, active) = tokens[i];
        if !active { out.push(ch); i += 1; continue; }
        let lower = ch.to_ascii_lowercase();
        if matches!(lower, 'y'|'m'|'d'|'h'|'s') {
            let mut end = i + 1;
            while end < tokens.len() && tokens[end].1 && tokens[end].0.eq_ignore_ascii_case(&ch) { end += 1; }
            let width = end-i;
            let next = tokens[end..].iter().find(|(c,a)| *a && matches!(c.to_ascii_lowercase(), 'y'|'m'|'d'|'h'|'s')).map(|(c,_)| c.to_ascii_lowercase());
            let n = match lower {
                'y' if width == 2 => year % 100, 'y' if width == 4 => year,
                'm' if width <= 2 && (previous == Some('h') || next == Some('s')) => (seconds / 60 % 60) as u32,
                'm' if width <= 2 => month, 'd' if width <= 2 => date,
                'h' if width <= 2 => (seconds / 3600 % 24) as u32, 's' if width <= 2 => (seconds % 60) as u32,
                _ => return None,
            };
            out.push_str(&format!("{n:0width$}")); previous=Some(lower); i=end;
        } else if matches!(ch,'/'|'-'|':'|' '|'.'|',') { out.push(ch); i+=1; } else { return None; }
    }
    Some(out)
}
