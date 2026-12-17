//! 📜️ Pure command extraction from declarative files.

use super::{space, CommandError, Policy};

/// 📍️ One source command and its declaration context.
#[derive(Debug, PartialEq, Eq)]
pub struct Row {
    pub line: usize,
    pub command: String,
    pub context: &'static str,
}

fn row(line: usize, command: impl Into<String>) -> Row {
    Row { line, command: command.into(), context: "line" }
}

/// 🐚️ Reads shell and PowerShell commands with authored comment prefixes.
pub fn shell(path: &str, text: &str, comments: &[&str], cancelled: &dyn Fn() -> bool) -> Result<Vec<Row>, CommandError> {
    let mut rows = Vec::new();
    let mut pending = String::new();
    let mut start = 0;
    for (index, line) in text.split('\n').enumerate() {
        if cancelled() {
            return Err(CommandError::Cancelled);
        }
        let line = line.trim_matches(space);
        if line.is_empty() || comments.iter().any(|prefix| line.starts_with(prefix)) {
            continue;
        }
        if pending.is_empty() {
            start = index + 1;
        } else {
            pending.push(' ');
        }
        if let Some(after) = line.strip_prefix('&').filter(|after| (path.ends_with(".ps1") || path.ends_with(".psm1")) && after.starts_with(space)) {
            pending.push_str("& ");
            pending.push_str(after.trim_start_matches(space));
        } else {
            pending.push_str(line);
        }
        if pending.ends_with(char::from(92)) || path.ends_with(".ps1") && pending.ends_with('`') {
            pending.pop();
            pending.truncate(pending.trim_end_matches(space).len());
        } else {
            rows.push(row(start, std::mem::take(&mut pending)));
        }
    }
    Ok(rows)
}

fn docker_body(command: &str) -> Option<&str> {
    let (directive, body) = command.split_once(space)?;
    let mut body = body.trim_start_matches(space);
    if directive.eq_ignore_ascii_case("HEALTHCHECK") {
        while body.starts_with("--") {
            body = body.split_once(space)?.1.trim_start_matches(space);
        }
        let (mode, remainder) = body.split_once(space)?;
        return mode.eq_ignore_ascii_case("CMD").then(|| remainder.trim_matches(space));
    }
    ["RUN", "ENTRYPOINT", "CMD"].iter().any(|kind| directive.eq_ignore_ascii_case(kind)).then_some(body)
}

/// 🐳️ Extracts shell form and delegates Docker's exec-array syntax to the JSON decoder.
pub fn dockerfile(text: &str, argv: &dyn Fn(&str) -> Option<String>, cancelled: &dyn Fn() -> bool) -> Result<Vec<Row>, CommandError> {
    let mut rows = Vec::new();
    let mut pending = String::new();
    let mut start = 0;
    for (index, line) in text.split('\n').enumerate() {
        if cancelled() {
            return Err(CommandError::Cancelled);
        }
        let line = line.trim_matches(space);
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if pending.is_empty() {
            start = index + 1;
        } else {
            pending.push(' ');
        }
        pending.push_str(line);
        if pending.ends_with(char::from(92)) {
            pending.pop();
            pending.truncate(pending.trim_end_matches(space).len());
            continue;
        }
        if let Some(body) = docker_body(&pending) {
            let parsed = body.starts_with('[').then(|| argv(body)).flatten();
            rows.push(row(start, parsed.unwrap_or_else(|| body.to_owned())));
        }
        pending.clear();
    }
    Ok(rows)
}

fn assignment<'a>(line:&'a str,separator:char,extra:&str)->Option<(&'a str,&'a str)>{
    let (key,value)=line.split_once(separator)?;
    let key=if separator=='=' {key.trim_end_matches(space)} else {key};
    let mut bytes=key.bytes();
    if !bytes.next().is_some_and(|byte|byte.is_ascii_alphabetic()||byte==b'_') ||
        !bytes.all(|byte|byte.is_ascii_alphanumeric()||byte==b'_'||extra.as_bytes().contains(&byte)){return None;}
    Some((key,value.trim_matches(space)))
}

fn quoted_prefix<'a>(text:&'a str,delimiters:&[&str])->Option<(usize,&'a str)> {
    delimiters.iter().find_map(|delimiter|{
        let body=text.strip_prefix(delimiter)?;
        let end=body.find(delimiter)?;
        Some((end+2*delimiter.len(),&body[..end]))
    })
}

const QUOTES:&[&str]=&["\"" ,"'"];

/// 🦀️ Extracts Cargo command keys and values in the alias table.
pub fn cargo_config(text:&str,keys:&[&str],cancelled:&dyn Fn()->bool)->Result<Vec<Row>,CommandError>{
    let mut rows=Vec::new();
    let mut alias=false;
    for (index,line) in text.split('\n').enumerate(){
        if cancelled(){return Err(CommandError::Cancelled);}
        let start=line.trim_start_matches(space);
        if let Some((header,_))=start.strip_prefix('[').and_then(|line|line.split_once(']')).filter(|(header,_)|!header.is_empty()){
            alias=header.trim_matches(space)=="alias";
            continue;
        }
        let Some((key,value))=assignment(start,'=',".-") else{continue};
        if value.is_empty()||!alias&&!keys.contains(&key){continue;}
        let command=if value.starts_with('['){
            let mut quoted=Vec::new();
            let mut offset=0;
            while let Some(index)=value[offset..].find(['\'','"']){
                let at=offset+index;
                if let Some((length,part))=quoted_prefix(&value[at..],QUOTES){
                    quoted.push(part);
                    offset=at+length;
                }else{offset=at+1;}
            }
            quoted.join(" ")
        }else if value.starts_with(['\'','"']){
            quoted_prefix(value,QUOTES).map(|(_,body)|body).unwrap_or_else(||{
                let end=value.char_indices().last().map_or(0,|(index,_)|index);
                value.get(1..end).unwrap_or("")
            }).to_owned()
        }else{value.to_owned()};
        rows.push(row(index+1,command));
    }
    Ok(rows)
}

fn bazel_scan(text:&str,mut command:impl FnMut(&str)->Option<(usize,String)>,rows:&mut Vec<Row>,cancelled:&dyn Fn()->bool)->Result<(),CommandError>{
    let(mut offset,mut line)=(0,1);
    while offset<text.len(){
        if cancelled(){return Err(CommandError::Cancelled);}
        let rest=&text[offset..];
        let length=if let Some((length,command))=command(rest){
            rows.push(row(line,command));
            length
        }else{rest.chars().next().unwrap().len_utf8()};
        line+=rest[..length].bytes().filter(|&byte|byte==b'\n').count();
        offset+=length;
    }
    Ok(())
}

/// 🏗️ Extracts Bazel command assignments, followed by execute-array entry points.
pub fn bazel(text:&str,keys:&[&str],cancelled:&dyn Fn()->bool)->Result<Vec<Row>,CommandError>{
    let triple=["\"\"\"","'''","\"","'"];
    let mut rows=Vec::new();
    bazel_scan(text,|rest|{
        for key in keys {
            let Some(value)=rest.strip_prefix(key).and_then(|value|value.trim_start_matches(space).strip_prefix('=')) else{continue};
            let value=value.trim_start_matches(space);
            if let Some((length,body))=quoted_prefix(value,&triple){return Some((rest.len()-value.len()+length,body.to_owned()));}
        }
        None
    },&mut rows,cancelled)?;
    bazel_scan(text,|rest|{
        let value=rest.strip_prefix("execute(")?.trim_start_matches(space).strip_prefix('[')?.trim_start_matches(space);
        let(length,entry)=quoted_prefix(value,QUOTES)?;
        Some((rest.len()-value.len()+length,format!("{entry} x")))
    },&mut rows,cancelled)?;
    Ok(rows)
}

/// 🧩️ Extracts authored YAML command keys and indented block lines.
pub fn yaml(text:&str, keys:&[&str], argv:&dyn Fn(&str)->Option<String>,cancelled:&dyn Fn()->bool)->Result<Vec<Row>,CommandError>{
    let mut rows=Vec::new();
    let mut block=None;
    for (index,line) in text.split('\n').enumerate(){
        if cancelled(){return Err(CommandError::Cancelled);}
        let start=line.trim_start_matches(space);
        let indent=line.len()-start.len();
        if let Some(parent)=block{
            if start.is_empty(){continue;}
            if indent>parent{
                if !start.starts_with('#'){rows.push(row(index+1,start.trim_end_matches(space)));}
                continue;
            }
            block=None;
        }
        let content=start.strip_prefix('-').filter(|text|text.starts_with(space)).map_or(start,|text|text.trim_start_matches(space));
        let Some((key,value))=assignment(content,':',"-") else{continue};
        if !keys.contains(&key)||value.is_empty()||value.starts_with('#'){continue;}
        if value.starts_with(['|','>']){block=Some(indent);continue;}
        let parsed=value.starts_with('[').then(||argv(value)).flatten();
        let value=parsed.as_deref().unwrap_or(value);
        let value=match value.as_bytes(){
            [quote@(b'\''|b'"'),..,end] if quote==end=>value.trim_matches(['\'','"']),
            [b'\''|b'"']=>"",
            _=>value,
        };
        rows.push(row(index+1,value));
    }
    Ok(rows)
}

/// 🗣️ The shared Markdown and JSON prose command rules.
pub struct Inline<'a>{
    pub verbs:Vec<&'a str>,
    pub modals:Vec<&'a str>,
    pub negations:Vec<&'a str>,
    pub verb_gap:usize,
    pub negation_window:usize,
    pub repo_payload:bool,
    pub prompts:Vec<&'a str>,
}

fn word(part:char)->bool{part=='_'||part.is_alphanumeric()}

impl Inline<'_>{
    fn prompt<'a>(&self,text:&'a str)->&'a str{
        let text=text.trim_start_matches(space);
        self.prompts.iter().filter(|&&value|value!="# ").find_map(|value|text.strip_prefix(value)).unwrap_or(text)
    }

    fn instruction(&self,before:&str,command:&str)->bool{
        if self.repo_payload&&command.split(space).find(|word|!word.is_empty())==Some("repo"){return true;}
        let lead=before.to_lowercase();
        let wants_verb=|suffix:&str|self.verbs.iter().any(|verb|suffix.strip_prefix(verb).is_some_and(|tail|
            tail.chars().next().is_none_or(|part|!word(part)) && !tail.contains(['`','.',';']) && tail.chars().count()<=self.verb_gap
        ));
        let list=lead.trim_start_matches(space);
        let marker=list.chars().next().filter(|part|matches!(part,'-'|'*'|'+')).map(|_|&list[1..]).or_else(||{
            let digits=list.bytes().take_while(u8::is_ascii_digit).count();
            (digits>0).then(||&list[digits..]).and_then(|tail|tail.strip_prefix(['.',')']))
        });
        let start=if wants_verb(&lead)||marker.is_some_and(|tail|wants_verb(tail.trim_start_matches(space))){Some(0)}else{
            let mut previous=None;
            lead.char_indices().find_map(|(offset,part)|{
                let tail=&lead[offset+part.len_utf8()..];
                let punctuation=matches!(part,'.'|':'|';'|'!'|'?'|')')&&wants_verb(tail.trim_start_matches(space));
                let modal=previous.is_none_or(|part|!word(part))&&self.modals.iter().any(|modal|
                    lead[offset..].strip_prefix(modal).filter(|tail|tail.starts_with(space)).is_some_and(|tail|wants_verb(tail.trim_start_matches(space)))
                );
                previous=Some(part);
                (punctuation||modal).then_some(offset)
            })
        };
        let Some(start)=start else{return false;};
        let(mut window,mut remaining)=(start,self.negation_window);
        while let Some((at,part))=lead[..window].char_indices().next_back(){
            if part.len_utf16()>remaining{break;}
            window=at;
            remaining-=part.len_utf16();
        }
        let window=&lead[window..];
        !self.negations.iter().any(|negation|window.match_indices(negation).any(|(at,matched)|
            window[..at].chars().next_back().is_none_or(|part|!word(part))&&
            window[at+matched.len()..].chars().next().is_none_or(|part|!word(part))
        ))
    }

    /// 🔤️ Selects instruction spans from Markdown lines and JSON prose values.
    pub fn commands(&self,text:&str,cancelled:&dyn Fn()->bool)->Result<Vec<String>,CommandError>{
        let mut commands=Vec::new();
        let mut cursor=0;
        while let Some(start)=text[cursor..].find('`').map(|at|at+cursor){
            if cancelled(){return Err(CommandError::Cancelled);}
            let Some(end)=text[start+1..].find('`').map(|at|at+start+1) else{break;};
            let body=&text[start+1..end];
            if body.is_empty()||body.contains('\n'){cursor=start+1;continue;}
            let command=self.prompt(body);
            if command.trim_matches(space).contains(space)&&self.instruction(&text[..start],command){commands.push(command.to_owned());}
            cursor=end+1;
        }
        Ok(commands)
    }
}

/// 📝️ Reads supported fenced shell blocks and shared instruction spans from Markdown.
pub fn markdown(text:&str,languages:&[&str],inline_spans:bool,inline:&Inline<'_>,cancelled:&dyn Fn()->bool)->Result<Vec<Row>,CommandError>{
    let mut rows=Vec::new();
    let mut fence=None;
    for(index,line)in text.split('\n').enumerate(){
        if cancelled(){return Err(CommandError::Cancelled);}
        let start=line.trim_start_matches(space);
        if let Some(marker)=start.chars().next().filter(|part|matches!(part,'`'|'~')){
            let count=start.chars().take_while(|&part|part==marker).count();
            if count>=3{
                fence=if fence.is_some(){None}else{
                    let rest=start[count..].trim_start_matches(space);
                    Some(rest.chars().take_while(|&part|part.is_ascii_alphanumeric()||matches!(part,'_'|'+'|'-')).collect::<String>().to_ascii_lowercase())
                };
                continue;
            }
        }
        if let Some(language)=fence.as_deref(){
            if languages.contains(&language){rows.push(Row{line:index+1,command:inline.prompt(line).to_owned(),context:"fence"});}
        }else if inline_spans{
            for command in inline.commands(line,cancelled)?{rows.push(Row{line:index+1,command,context:"inline"});}
        }
    }
    Ok(rows)
}

/// 🧾️ A live declaration found in one extracted command.
#[derive(Debug, PartialEq, Eq)]
pub struct Finding<'a> {
    pub line: usize,
    pub tool: &'a str,
    pub word: String,
    pub context: &'static str,
}

/// 🔎️ Applies the same exclusions, tool families and allowances to every native extractor.
pub fn findings<'a>(policy: &Policy<'a>, path: &str, rows: &[Row], cancelled: &dyn Fn() -> bool) -> Result<Vec<Finding<'a>>, CommandError> {
    let mut findings = Vec::new();
    if policy.excluded(path).is_some() || policy.kind(path).is_none() {
        return Ok(findings);
    }
    for row in rows {
        for invocation in policy.commands(&row.command, cancelled)? {
            if invocation.enforced && policy.allowed(path, invocation.tool, row.context).is_none() {
                findings.push(Finding { line: row.line, tool: invocation.tool, word: invocation.word, context: row.context });
            }
        }
    }
    Ok(findings)
}
