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
        (14,"mm-dd-yy")|(20,"h:mm")|(21,"h:mm:ss")|(22,"m/d/yy h:mm")|(45,"mm:ss")|(46,"[h]:mm:ss")=>{
            if value<0.0||value>3_000_000.0{return None}
            let id=format.format_id;let seconds=(value*86400.0+0.5).floor() as u64;
            let day=value.floor() as u64;let hour=seconds/3600-day*24;let minute=(seconds/60)%60;let second=seconds%60;
            match id{
                14=>{let(y,m,d)=semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::xlsx_date_from_serial(day,format.date_system?==XlsxDateSystem::Calendar1904)?;Some(format!("{m:02}-{d:02}-{:02}",y%100))},
                20=>Some(format!("{hour}:{minute:02}")),21=>Some(format!("{hour}:{minute:02}:{second:02}")),
                22=>{let(y,m,d)=semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::xlsx_date_from_serial(day,format.date_system?==XlsxDateSystem::Calendar1904)?;Some(format!("{m}/{d}/{:02} {hour}:{minute:02}",y%100))},
                45=>Some(format!("{minute:02}:{second:02}")),46=>Some(format!("{}:{minute:02}:{second:02}",seconds/3600)),_=>None,
            }
        },_=>None,
    }
}
