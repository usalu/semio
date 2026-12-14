//! 🔢 Bounded presentation for supported built-in XLSX number formats.
use super::{Locale,XlsxCellNumberFormat,XlsxDateSystem};

fn integer_text(value:i64,grouped:bool,locale:Locale)->String {
    let negative=value<0;let digits=value.unsigned_abs().to_string();let mut result=String::new();
    if negative{result.push('-')}
    for (index,ch) in digits.chars().enumerate(){if grouped&&index>0&&(digits.len()-index)%3==0{result.push(match locale{Locale::En=>',',Locale::De=>'.'})}result.push(ch)}result
}

fn numeric(value:f64,precision:u32,grouped:bool,percent:bool,locale:Locale)->Option<String>{
    let factor=10_u64.pow(precision);let scaled=value*if percent{100.0}else{1.0}*factor as f64;
    if !scaled.is_finite()||scaled.abs()>9_000_000_000_000_000.0{return None}
    let rounded=(scaled+0.5).floor() as i64;let negative=rounded<0;let magnitude=rounded.unsigned_abs();
    let whole=i64::try_from(magnitude/u64::from(factor)).ok()?;let mut result=integer_text(if negative{-whole}else{whole},grouped,locale);
    if negative&&whole==0{result.insert(0,'-')}
    if precision>0{result.push(match locale{Locale::En=>'.',Locale::De=>','});result.push_str(&format!("{:0width$}",magnitude%factor,width=precision as usize));}
    if percent{result.push('%')}Some(result)
}

fn date(day:u64,system:XlsxDateSystem)->Option<(u32,u32,u32)>{
    if system==XlsxDateSystem::Calendar1900&&day==0{return Some((1900,1,0))}
    if system==XlsxDateSystem::Calendar1900&&day==60{return Some((1900,2,29))}
    let (mut year,mut days)=match system{XlsxDateSystem::Calendar1900=>(1900,day.checked_sub(if day>60{2}else{1})?),XlsxDateSystem::Calendar1904=>(1904,day)};
    while year<=9999{let leap=year%4==0&&(year%100!=0||year%400==0);let n=if leap{366}else{365};if days<n{break}days-=n;year+=1}
    if year>9999{return None}let leap=year%4==0&&(year%100!=0||year%400==0);let lengths=[31,if leap{29}else{28},31,30,31,30,31,31,30,31,30,31];
    for (month,length) in lengths.into_iter().enumerate(){if days<length{return Some((year,month as u32+1,days as u32+1))}days-=length}None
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
                14=>{let(y,m,d)=date(day,format.date_system?)?;Some(format!("{m:02}-{d:02}-{:02}",y%100))},
                20=>Some(format!("{hour}:{minute:02}")),21=>Some(format!("{hour}:{minute:02}:{second:02}")),
                22=>{let(y,m,d)=date(day,format.date_system?)?;Some(format!("{m}/{d}/{:02} {hour}:{minute:02}",y%100))},
                45=>Some(format!("{minute:02}:{second:02}")),46=>Some(format!("{}:{minute:02}:{second:02}",seconds/3600)),_=>None,
            }
        },_=>None,
    }
}
