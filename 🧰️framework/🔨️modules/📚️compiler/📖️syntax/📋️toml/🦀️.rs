//! 📋️ Reads bounded Cargo TOML documents while preserving declaration order.

pub type Table = Vec<(String, Value)>;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum TableKind {Implicit,Explicit,Dotted}


#[derive(Clone, Debug, Default)]
pub enum Value {
    #[default]
    Absent,
    Text(String),
    Flag(bool),
    Integer(i64),
    Float(f64),
    Date,
    Array(Vec<Value>),
    Table(Table,TableKind),
    Inline(Table),
    Tables(Vec<Value>),
}

impl Value {
    pub fn get(&self, key:&str)->&Self {
        self.table().into_iter().flatten().find(|(name,_)|name==key).map(|(_,value)|value).unwrap_or(&Self::Absent)
    }
    pub fn text(&self)->Option<&str> {if let Self::Text(value)=self {Some(value)}else{None}}
    pub fn flag(&self)->bool {matches!(self,Self::Flag(true))}
    pub fn absent(&self)->bool {matches!(self,Self::Absent)}
    pub fn table(&self)->Option<&Table> {if let Self::Table(table,_)|Self::Inline(table)=self {Some(table)}else{None}}
    pub fn entries(&self)->impl Iterator<Item=(&str,&Self)> {self.table().into_iter().flatten().map(|(key,value)|(key.as_str(),value))}
    pub fn items(&self)->&[Self] {if let Self::Array(list)|Self::Tables(list)=self {list}else{&[]}}
    pub fn whole(&self)->Option<u64> {
        match self {
            Self::Integer(value)=>u64::try_from(*value).ok(),
            Self::Float(value) if value.is_finite()&&*value>=0.&&value.fract()==0.&&*value<u64::MAX as f64=>Some(*value as u64),
            _=>None,
        }
    }
    fn blank()->Self {Self::Table(Vec::new(),TableKind::Implicit)}
}

impl std::ops::Index<&str> for Value {
    type Output=Value;
    fn index(&self,key:&str)->&Value {self.get(key)}
}

#[derive(Debug)]
pub struct Error { pub line:usize,pub reason:&'static str }

impl std::fmt::Display for Error {
    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {write!(f,"{} at line {}",self.reason,self.line)}
}

struct Reader<'a> { source:&'a str,at:usize }

impl Reader<'_> {
    fn rest(&self)->&str {&self.source[self.at..]}
    fn peek(&self)->Option<char> {self.rest().chars().next()}
    fn take(&mut self)->Option<char> {let value=self.peek()?;self.at+=value.len_utf8();Some(value)}
    fn consume(&mut self,text:&str)->bool {if self.rest().starts_with(text){self.at+=text.len();true}else{false}}
    fn error(&self,reason:&'static str)->Error {Error{line:1+self.source[..self.at].bytes().filter(|&b|b==b'\n').count(),reason}}
    fn expect(&mut self,text:&str)->Result<(),Error> {if self.consume(text){Ok(())}else{Err(self.error("unexpected TOML token"))}}
    fn horizontal(&mut self){while matches!(self.peek(),Some(' '| '\t')){self.take();}}
    fn comment(&mut self){if self.consume("#"){self.at+=self.rest().find('\n').unwrap_or(self.rest().len());}}
    fn layout(&mut self){loop{self.horizontal();self.comment();if !self.consume("\r\n")&&!self.consume("\n"){break;}}}
    fn finish_line(&mut self)->Result<(),Error>{
        self.horizontal();self.comment();
        if self.rest().is_empty()||self.consume("\r\n")||self.consume("\n"){Ok(())}else{Err(self.error("expected end of TOML line"))}
    }

    fn string(&mut self,quote:char,multiple:bool)->Result<String,Error>{
        let marker=quote.to_string();self.take();
        let multiline=multiple&&self.consume(&marker.repeat(2));
        if multiline&& !self.consume("\r\n"){self.consume("\n");}
        let mut output=String::new();
        while let Some(value)=self.take(){
            if value==quote {
                if !multiline{return Ok(output);}
                if self.consume(&marker.repeat(2)){
                    for _ in 0..2{if self.consume(&marker){output.push(quote);}else{break;}}
                    return Ok(output);
                }
                output.push(quote);continue;
            }
            if value=='\n'&&!multiline{return Err(self.error("newline in TOML string"));}
            if value!='\\'||quote=='\'' {
                if value=='\r'&&multiline&&self.consume("\n"){output.push('\n');}
                else if value.is_control()&&!matches!(value,'\t'|'\n'){return Err(self.error("control character in TOML string"));}
                else{output.push(value);}
                continue;
            }
            if multiline&&matches!(self.peek(),Some(' '| '\t'|'\n'|'\r')){
                self.horizontal();
                if !self.consume("\r\n")&&!self.consume("\n"){return Err(self.error("invalid TOML string continuation"));}
                while self.peek().is_some_and(|c|matches!(c,' '|'\t'|'\r'|'\n')){self.take();}
                continue;
            }
            output.push(match self.take(){
                Some('b')=>'\u{8}',Some('f')=>'\u{c}',Some('n')=>'\n',Some('r')=>'\r',Some('t')=>'\t',
                Some('e')=>'\u{1b}',Some('"')=>'"',Some('\\')=>'\\',
                Some(selector @ ('u'|'U'|'x'))=>{
                    let count=match selector{'u'=>4,'U'=>8,_=>2};let end=self.at+count;
                    let digits=self.source.get(self.at..end).ok_or_else(||self.error("invalid TOML escape"))?;
                    let value=u32::from_str_radix(digits,16).ok().and_then(char::from_u32).ok_or_else(||self.error("invalid TOML escape"))?;
                    self.at=end;value
                }
                _=>return Err(self.error("invalid TOML escape")),
            });
        }
        Err(self.error("unclosed TOML string"))
    }

    fn keys(&mut self)->Result<Vec<String>,Error>{
        let mut keys=Vec::new();
        loop{
            self.horizontal();
            let key=match self.peek(){
                Some(quote @ ('\''|'"'))=>self.string(quote,false)?,
                _=>{
                    let count=self.rest().bytes().take_while(|byte|byte.is_ascii_alphanumeric()||matches!(byte,b'_'|b'-')).count();
                    if count==0{return Err(self.error("expected TOML key"));}
                    let key=self.rest()[..count].to_owned();self.at+=count;key
                }
            };
            keys.push(key);
            self.horizontal();
            if keys.len()>64{return Err(self.error("TOML path exceeds nesting bound"));}
            if !self.consume("."){return Ok(keys);}
        }
    }

    fn atom(&mut self)->Result<Value,Error>{
        let mut count=self.rest().find(|c:char|c.is_ascii_whitespace()||matches!(c,','|']'|'}'|'#')).unwrap_or(self.rest().len());
        if count==10&&date(&self.rest()[..count])&&self.rest().as_bytes().get(count)==Some(&b' '){
            let next=&self.rest()[count+1..];
            let length=next.find(|c:char|c.is_ascii_whitespace()||matches!(c,','|']'|'}'|'#')).unwrap_or(next.len());
            if date(next.get(..length).unwrap_or_default()){count+=1+length;}
        }
        let raw=&self.source[self.at..self.at+count];self.at+=count;
        match raw{
            "true"=>return Ok(Value::Flag(true)),"false"=>return Ok(Value::Flag(false)),
            "nan"|"+nan"|"-nan"=>return Ok(Value::Float(f64::NAN)),
            "inf"|"+inf"=>return Ok(Value::Float(f64::INFINITY)),"-inf"=>return Ok(Value::Float(f64::NEG_INFINITY)),_=>{},
        }
        for (prefix,radix) in [("0x",16),("0o",8),("0b",2)]{
            if let Some(value)=raw.strip_prefix(prefix){
                if !digits(value,radix){return Err(self.error("invalid TOML integer"));}
                return i64::from_str_radix(&value.replace('_',""),radix).map(Value::Integer).map_err(|_|self.error("invalid TOML integer"));
            }
        }
        let unsigned=raw.strip_prefix(['+','-']).unwrap_or(raw);
        let (mantissa,exponent)=unsigned.find(['e','E']).map_or((unsigned,None),|at|(&unsigned[..at],Some(&unsigned[at+1..])));
        let (whole,fraction)=mantissa.split_once('.').map_or((mantissa,None),|(whole,fraction)|(whole,Some(fraction)));
        if digits(whole,10)&&(whole=="0"||!whole.starts_with('0'))&&fraction.is_none_or(|value|digits(value,10))
            &&exponent.is_none_or(|value|digits(value.strip_prefix(['+','-']).unwrap_or(value),10)){
            let signed=raw.replace('_',"");
            if fraction.is_none()&&exponent.is_none(){
                return signed.parse::<i64>().map(Value::Integer).map_err(|_|self.error("invalid TOML integer"));
            }
            return signed.parse::<f64>().map(Value::Float).map_err(|_|self.error("invalid TOML float"));
        }
        if date(raw){return Ok(Value::Date);}
        Err(self.error("invalid TOML value"))
    }

    fn value(&mut self,depth:usize)->Result<Value,Error>{
        if depth>=64{return Err(self.error("TOML value exceeds nesting bound"));}
        self.horizontal();
        match self.peek(){
            Some(quote @ ('\''|'"'))=>Ok(Value::Text(self.string(quote,true)?)),
            Some('[')=>{
                self.take();self.layout();let mut items=Vec::new();
                while !self.consume("]"){
                    items.push(self.value(depth+1)?);self.layout();
                    if !self.consume(","){self.expect("]")?;break;}
                    self.layout();
                }
                Ok(Value::Array(items))
            }
            Some('{')=>{
                self.take();self.layout();let mut entries=Vec::new();
                while !self.consume("}"){
                    let keys=self.keys()?;self.expect("=")?;let value=self.value(depth+1)?;
                    assign(&mut entries,&keys,value).map_err(|reason|self.error(reason))?;
                    self.layout();
                    if !self.consume(","){self.expect("}")?;break;}
                    self.layout();
                }
                Ok(Value::Inline(entries))
            }
            _=>self.atom(),
        }
    }
}

fn digits(text:&str,radix:u32)->bool{
    !text.is_empty()&&text.split('_').all(|part|!part.is_empty()&&part.bytes().all(|byte|char::from(byte).is_digit(radix)))
}

fn date(text:&str)->bool{
    let bytes=text.as_bytes();
    if bytes.len()<8||!bytes.iter().all(|byte|byte.is_ascii_digit()||matches!(byte,b'T'|b't'|b'Z'|b'z'|b'-'|b'+'|b':'|b'.'|b' ')){return false;}
    let date=bytes.get(4)==Some(&b'-')&&bytes.get(7)==Some(&b'-')&&bytes.len()>=10;
    let time=bytes.get(2)==Some(&b':')&&bytes.get(5)==Some(&b':');
    date||time
}

fn find<'a>(table:&'a mut Table,key:&str,initial:impl FnOnce()->Value)->&'a mut Value {
    if let Some(index)=table.iter().position(|(name,_)|name==key){return &mut table[index].1;}
    table.push((key.to_owned(),initial()));
    &mut table.last_mut().unwrap().1
}

fn nested(table:&mut Value)->Result<&mut Table,&'static str>{
    match table{
        Value::Table(value,_)=>Ok(value),
        Value::Tables(tables)=>tables.last_mut().ok_or("empty TOML table array").and_then(nested),
        _=>Err("TOML key already contains a value"),
    }
}

fn tables<'a>(mut current:&'a mut Table,path:&[String])->Result<&'a mut Table,&'static str>{
    for key in path{current=nested(find(current,key,Value::blank))?;}
    Ok(current)
}

fn assign(table:&mut Table,path:&[String],value:Value)->Result<(),&'static str>{
    let (key,parents)=path.split_last().ok_or("missing TOML key")?;
    let mut table=table;
    for key in parents{table=nested(find(table,key,||Value::Table(Vec::new(),TableKind::Dotted)))?;}
    if table.iter().any(|(name,_)|name==key){return Err("duplicate TOML key");}
    table.push((key.clone(),value));Ok(())
}

/// 📌 Reads a string field from the named TOML table. An empty table path selects the root.
pub fn string_field(source: &str, table: &str, key: &str) -> Option<String> {
    let document = parse(source, &|| false).ok()?;
    let mut value = &document;
    if !table.is_empty() {
        for segment in table.split('.') {
            value = value.get(segment);
        }
    }
    value.get(key).text().map(str::to_owned)
}

/// 🔑️ Parses one Cargo TOML document from a bounded source buffer.
pub fn parse(text:&str,cancelled:&dyn Fn()->bool)->Result<Value,Error>{
    let mut reader=Reader{source:text.strip_prefix('\u{feff}').unwrap_or(text),at:0};
    let mut table=Vec::new();let mut path=Vec::new();
    reader.layout();
    while reader.peek().is_some(){
        if cancelled(){return Err(reader.error("cancelled TOML read"));}
        if reader.consume("["){
            let array=reader.consume("[");path=reader.keys()?;
            reader.expect(if array{"]]"}else{"]"})?;
            if array{
                let (key,parents)=path.split_last().unwrap();
                let current=tables(&mut table,parents).map_err(|reason|reader.error(reason))?;
                match find(current,key,||Value::Tables(Vec::new())){
                    Value::Tables(values)=>values.push(Value::blank()),
                    _=>return Err(reader.error("TOML table array conflicts with existing key")),
                }
            }else{
                let (key,parents)=path.split_last().unwrap();
                let current=tables(&mut table,parents).map_err(|reason|reader.error(reason))?;
                match find(current,key,Value::blank){
                    Value::Table(_,kind @ TableKind::Implicit)=>*kind=TableKind::Explicit,
                    _=>return Err(reader.error("duplicate TOML table")),
                }
            }
        }else{
            let keys=reader.keys()?;reader.expect("=")?;let value=reader.value(0)?;
            let current=tables(&mut table,&path).map_err(|reason|reader.error(reason))?;
            assign(current,&keys,value).map_err(|reason|reader.error(reason))?;
        }
        reader.finish_line()?;reader.layout();
    }
    Ok(Value::Table(table,TableKind::Explicit))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value as Json;

    #[test]
    fn cargo_toml_documents_match_the_shared_fixture() {
        let suite: Json = serde_json::from_str(include_str!("../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/⌨️command/🧪️tests/cargo-toml.json")).unwrap();
        let base = suite["base"].as_str().unwrap();
        assert_eq!(parse(suite["lock"].as_str().unwrap(), &|| false).unwrap()["version"].whole(), Some(4));
        for row in suite["documents"].as_array().unwrap() {
            let input = format!("{}{}", base, row["extension"].as_str().unwrap());
            let document = parse(&input, &|| false);
            assert_eq!(document.is_ok(), row["valid"].as_bool().unwrap(), "{}", row["name"]);
            if let Ok(document) = document {
                assert_eq!(document["package"]["name"].text(), Some("limits-toml"));
            }
        }
        assert!(parse(base, &|| true).is_err());
    }
}
