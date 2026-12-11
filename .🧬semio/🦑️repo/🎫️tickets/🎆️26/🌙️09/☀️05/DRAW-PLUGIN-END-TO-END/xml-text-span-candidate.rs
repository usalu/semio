pub fn xml_unescape_text(s: &str) -> Result<String, String> {
    let Some(mut entity_start) = s.find('&') else { return Ok(s.to_owned()) };
    let mut out = String::with_capacity(s.len());
    let mut copied = 0;
    loop {
        out.push_str(&s[copied..entity_start]);
        let rest = &s[entity_start..];
        let end = rest.find(';').ok_or_else(|| format!("unterminated entity reference at byte {entity_start}"))?;
        let entity = &rest[1..end];
        let decoded = if let Some(numeric) = entity.strip_prefix('#') {
            let code = if let Some(hex) = numeric.strip_prefix('x').or_else(|| numeric.strip_prefix('X')) {
                u32::from_str_radix(hex, 16).map_err(|_| format!("invalid hex character reference &{entity};"))?
            } else {
                numeric.parse::<u32>().map_err(|_| format!("invalid decimal character reference &{entity};"))?
            };
            char::from_u32(code).ok_or_else(|| format!("invalid unicode scalar &{entity};"))?
        } else {
            match entity {
                "amp" => '&',
                "lt" => '<',
                "gt" => '>',
                "quot" => '"',
                "apos" => '\'',
                other => return Err(format!("unknown entity &{other};")),
            }
        };
        out.push(decoded);
        copied = entity_start + end + 1;
        let remaining = &s[copied..];
        let Some(next) = remaining.find('&') else {
            out.push_str(remaining);
            return Ok(out);
        };
        entity_start = copied + next;
    }
}
