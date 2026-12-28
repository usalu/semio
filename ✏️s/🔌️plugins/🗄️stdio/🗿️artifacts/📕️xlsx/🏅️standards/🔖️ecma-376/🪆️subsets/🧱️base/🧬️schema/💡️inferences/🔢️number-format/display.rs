//! 🔢 Bounded presentation for supported built-in XLSX number formats.
use super::{Locale,XlsxCellNumberFormat,XlsxDateSystem};

fn numeric(value:f64,precision:u32,grouped:bool,percent:bool,locale:Locale)->Option<String>{
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::number_format::format_canonical_number;
    let mut mask = if grouped { "#,##0".to_owned() } else { "0".to_owned() };
    if precision > 0 { mask.push('.'); mask.push_str(&"0".repeat(precision as usize)); }
    if percent { mask.push('%'); }
    let result = format_canonical_number(value, &mask, false)?;
    Some(match locale { Locale::En => result, Locale::De => result.chars().map(|ch| match ch { ',' => '.', '.' => ',', other => other }).collect() })
}

/// 🖼️ Formats only the supported built-ins; unsupported codes and unrepresentable values fall back to the caller.
pub fn format_standard_number(value:f64,format:&XlsxCellNumberFormat,locale:Locale)->Option<String>{
    if !value.is_finite(){return None}
    let code=format.format_code.as_deref()?;
    match (format.format_id,code){
        (1,"0")=>numeric(value,0,false,false,locale),(2,"0.00")=>numeric(value,2,false,false,locale),
        (3,"#,##0")=>numeric(value,0,true,false,locale),(4,"#,##0.00")=>numeric(value,2,true,false,locale),
        (9,"0%")=>numeric(value,0,false,true,locale),(10,"0.00%")=>numeric(value,2,false,true,locale),
        (47,"mmss.0")=>format_fractional_seconds(value,locale),
        (12,"# ?/?")=>format_fraction(value,1,9),(13,"# ??/??")=>format_fraction(value,2,99),
        (14,"mm-dd-yy")|(15,"d-mmm-yy")|(16,"d-mmm")|(17,"mmm-yy") if (0.0..=3_000_000.0).contains(&value)=>format_calendar_date(value.floor() as u64,format.format_id,format.date_system?,locale),
        (18,"h:mm AM/PM")|(19,"h:mm:ss AM/PM")|(20,"h:mm")|(21,"h:mm:ss")|(22,"m/d/yy h:mm")|(45,"mm:ss")|(46,"[h]:mm:ss")=>{
            if value<0.0||value>3_000_000.0{return None}
            let id=format.format_id;let seconds=(value*86400.0+0.5).floor() as u64;
            let day=seconds/86400;
            let hour=seconds/3600%24;let minute=(seconds/60)%60;let second=seconds%60;
            match id{
                18|19=>Some(format_meridiem(hour,minute,second,id==19,locale)),
                20=>Some(format!("{hour}:{minute:02}")),21=>Some(format!("{hour}:{minute:02}:{second:02}")),
                22=>{let(y,m,d)=semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::xlsx_date_from_serial(day,format.date_system?==XlsxDateSystem::Calendar1904)?;Some(format!("{m}/{d}/{:02} {hour}:{minute:02}",y%100))},
                45=>Some(format!("{minute:02}:{second:02}")),46=>Some(format!("{}:{minute:02}:{second:02}",seconds/3600)),_=>None,
            }
        },_=>None,
    }
}


fn format_fraction(value: f64, width: usize, maximum_denominator: u64) -> Option<String> {
    let magnitude = value.abs();
    if magnitude >= u64::MAX as f64 { return None; }
    let fraction = magnitude.fract();
    let mut whole = magnitude.floor() as u64;
    let (mut numerator, mut denominator, mut error) = (0, 1, f64::INFINITY);
    for divisor in 1..=maximum_denominator {
        let multiple = (fraction * divisor as f64).round() as u64;
        let distance = (fraction - multiple as f64 / divisor as f64).abs();
        if distance < error {
            (numerator, denominator, error) = (multiple, divisor, distance);
        }
        if distance == 0.0 { break; }
    }
    whole += numerator / denominator;
    numerator %= denominator;
    let sign = if value < 0.0 { "-" } else { "" };
    if numerator == 0 {
        let padding = "\u{2007}".repeat(width);
        return Some(format!("{sign}{whole} {padding} {padding}"));
    }
    let whole = if whole == 0 { String::new() } else { whole.to_string() };
    Some(format!("{sign}{whole} {numerator:\u{2007}>width$}/{denominator:\u{2007}<width$}"))
}

fn format_calendar_date(day: u64, id: u32, epoch: XlsxDateSystem, locale: Locale) -> Option<String> {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::xlsx_date_from_serial;
    let (year, month, day) = xlsx_date_from_serial(day, epoch == XlsxDateSystem::Calendar1904)?;
    let year = year % 100;
    if id == 14 { return Some(format!("{month:02}-{day:02}-{year:02}")); }
    let months = match locale {
        Locale::En => ["Jan","Feb","Mar","Apr","May","Jun","Jul","Aug","Sep","Oct","Nov","Dec"],
        Locale::De => ["Jan","Feb","Mär","Apr","Mai","Jun","Jul","Aug","Sep","Okt","Nov","Dez"],
    };
    let month = months.get(month.checked_sub(1)? as usize)?;
    match id {
        15 => Some(format!("{day}-{month}-{year:02}")),
        16 => Some(format!("{day}-{month}")),
        17 => Some(format!("{month}-{year:02}")),
        _ => None,
    }
}


/// 🕰 Formats the nearest decimal second within the serial's current clock minute.
fn format_fractional_seconds(value: f64, locale: Locale) -> Option<String> {
    if !(0.0..=3_000_000.0).contains(&value) { return None; }
    let seconds = value * 86_400.0;
    let seconds = seconds + 8.0 * f64::EPSILON * seconds.max(1.0);
    let minutes = (seconds / 60.0).floor() as u64;
    let tenths = ((seconds - minutes as f64 * 60.0) * 10.0).round().clamp(0.0, 599.0) as u64;
    let decimal = match locale { Locale::En => '.', Locale::De => ',' };
    Some(format!("{:02}{:02}{decimal}{}", minutes % 60, tenths / 10, tenths % 10))
}

fn format_meridiem(hour: u64, minute: u64, second: u64, include_second: bool, locale: Locale) -> String {
    let period = match (locale, hour < 12) {
        (Locale::En, true) => "AM",
        (Locale::En, false) => "PM",
        (Locale::De, true) => "vorm.",
        (Locale::De, false) => "nachm.",
    };
    let clock_hour = (hour + 11) % 12 + 1;
    if include_second { format!("{clock_hour}:{minute:02}:{second:02} {period}") }
    else { format!("{clock_hour}:{minute:02} {period}") }
}

/// 🖼 Applies supported authored masks or built-in formats to a worksheet number.
pub(super) fn format_presented_number(value: f64, format: &XlsxCellNumberFormat, locale: Locale) -> Option<String> {
    if format.format_id < 164 {
        return format_standard_number(value, format, locale);
    }
    let code = format.format_code.as_deref()?;
    render_custom_numeric(value, code, locale)
        .or_else(|| render_custom_date(value, code, format.date_system?))
}

fn render_custom_numeric(number: f64, code: &str, locale: Locale) -> Option<String> {
    let mut tokens = Vec::new();
    let mut chars = code.chars();
    let mut quoted = false;
    while let Some(ch) = chars.next() {
        match ch {
            '"' => quoted = !quoted,
            '\\' if !quoted => tokens.push((chars.next()?, false)),
            _ => tokens.push((ch, !quoted)),
        }
    }
    if quoted { return None; }
    let first = tokens.iter().position(|(ch, active)| *active && matches!(*ch, '0' | '#'))?;
    let last = tokens.iter().rposition(|(ch, active)| *active && matches!(*ch, '0' | '#'))?;
    if tokens[first..=last].iter().any(|(ch, active)| !*active || !matches!(*ch, '0' | '#' | '.' | ',')) { return None; }
    let outer = tokens[..first].iter().chain(tokens[last + 1..].iter());
    if outer.clone().any(|(ch, active)| *active && !matches!(*ch, '%' | ' ' | '$' | '-' | '+' | '(' | ')')) { return None; }
    let percent = outer.filter(|(ch, active)| *active && *ch == '%').count();
    if percent > 1 { return None; }
    let mut mask: String = tokens[first..=last].iter().map(|(ch, _)| ch).collect();
    if percent == 1 { mask.push('%'); }
    let text = semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::number_format::format_canonical_number(number, &mask, false)?;
    let text = if percent == 1 { text.strip_suffix('%')? } else { text.as_str() };
    let (sign, digits) = text.strip_prefix('-').map_or(("", text), |digits| ("-", digits));
    let digits: String = match locale { Locale::En => digits.into(), Locale::De => digits.chars().map(|ch| match ch { ',' => '.', '.' => ',', other => other }).collect() };
    let prefix: String = tokens[..first].iter().map(|(ch, _)| ch).collect();
    let suffix: String = tokens[last + 1..].iter().map(|(ch, _)| ch).collect();
    Some(format!("{sign}{prefix}{digits}{suffix}"))
}

/// 📅 Renders supported authored calendar masks using the workbook's declared epoch.
fn render_custom_date(number: f64, code: &str, epoch: XlsxDateSystem) -> Option<String> {
    let (mut quoted, mut escaped, mut date) = (false, false, false);
    for ch in code.chars() {
        if escaped { escaped = false; continue; }
        if ch == '\\' && !quoted { escaped = true; continue; }
        if ch == '"' { quoted = !quoted; continue; }
        if !quoted && ch == ';' { return None; }
        if !quoted && matches!(ch.to_ascii_lowercase(), 'y' | 'm' | 'd' | 'h' | 's') { date = true; }
    }
    if quoted || escaped || !date { return None; }
    if !number.is_finite() || !(0.0..3_000_001.0).contains(&number) { return None; }
    let seconds = (number * 86400.0).floor();
    semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::number_format::format_canonical_number(seconds / 86400.0, code, epoch == XlsxDateSystem::Calendar1904)
}
