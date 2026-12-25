//! 📊️ Packing list as RFC 4180 CSV. <https://www.rfc-editor.org/rfc/rfc4180>

use super::{CodecError, Locale, PlacedItem};
use std::borrow::Cow;

/// 🧾️ Localised header, then one row per item in caller order. Numbers use a decimal point; text that a spreadsheet would run as a formula gets a leading apostrophe.
pub fn export_packing_csv(items: &[PlacedItem], locale: Locale) -> Result<String, CodecError> {
    let (header, yes, no) = match locale {
        Locale::En => ("part,copy,label,container,container copy,x mm,y mm,z mm,qx,qy,qz,qw,mass kg,pinned", "yes", "no"),
        Locale::De => ("Teil,Kopie,Bezeichnung,Behälter,Behälterkopie,x mm,y mm,z mm,qx,qy,qz,qw,Masse kg,fixiert", "ja", "nein"),
    };
    let mut out = format!("{header}\r\n");
    for (at, item) in items.iter().enumerate() {
        let p = item.pose;
        let numbers = [p.x, p.y, p.z, p.qx, p.qy, p.qz, p.qw, item.mass];
        if !numbers.iter().all(|v| v.is_finite()) {
            return Err(CodecError::NonFinite { at });
        }
        let mut row = vec![
            field(&item.part_id).into_owned(),
            item.copy.to_string(),
            field(item.label.as_deref().unwrap_or("")).into_owned(),
            field(&item.container_id).into_owned(),
            item.container_copy.to_string(),
        ];
        row.extend(numbers.iter().map(f64::to_string));
        row.push(if item.pinned { yes } else { no }.into());
        out.push_str(&row.join(","));
        out.push_str("\r\n");
    }
    Ok(out)
}

fn field(text: &str) -> Cow<'_, str> {
    let safe: Cow<str> = if text.starts_with(['=', '+', '-', '@', '\t', '\r']) { format!("'{text}").into() } else { text.into() };
    if safe.contains([',', '"', '\r', '\n']) {
        format!("\"{}\"", safe.replace('"', "\"\"")).into()
    } else {
        safe
    }
}
