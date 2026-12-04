//! 📋️ Renders the captured verification facts from the caller's issued tool probes.

use serde_json::{json,Value};
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use std::{io::{self, Read},path::Path,process::Command,sync::LazyLock};

static CONTRACT: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🧬️schema/🔣️.json")).expect("authored verification report schema"));
static CATALOGUE: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(include_str!("../🔣️.json")).expect("authored tool table")["messages"].clone());
static REQUEST: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| OwnedJsonSchemaValidator::compile(&json!({
    "$ref":"#/definitions/Request","definitions":CONTRACT["definitions"]
}).to_string()).expect("authored verification request"));

fn policy() -> &'static Value { &CONTRACT["definitions"]["Protocol"]["const"] }

fn fill(template:&str,fields:&[(&str,&str)]) -> String {
    let mut parts=template.split('{');
    let mut result=String::from(parts.next().unwrap_or_default());
    for part in parts {
        if let Some((name,tail))=part.split_once('}') {
            if let Some((_,value))=fields.iter().find(|(key,_)|*key==name) {
                result.push_str(value);
                result.push_str(tail);
                continue;
            }
        }
        result.push('{');result.push_str(part);
    }
    result
}

fn text(language:Option<&str>,key:&str,fields:&[(&str,&str)]) -> String {
    let one=|language:&str|fill(CATALOGUE["texts"][key][language].as_str().expect("authored verification text"),fields);
    language.map_or_else(||CATALOGUE["languages"].as_array().expect("authored languages").iter()
        .map(|language|one(language.as_str().expect("authored language"))).collect::<Vec<_>>().join(" / "),one)
}

fn pad(value:&str,width:usize) -> String {
    let mut result=String::from(value);
    result.extend(std::iter::repeat_n(' ',width.saturating_sub(value.encode_utf16().count())));
    result
}

fn matches(found:&str,pin:&str) -> bool { found==pin||found.strip_prefix(pin).is_some_and(|tail|tail.starts_with('.')) }

fn render(input:&Value) -> Value {
    let language=input["language"].as_str();
    let reports=input["reports"].as_array().expect("validated reports");
    let mut lines=vec![text(language,"header",&[])];
    let mut problems=0;
    for report in reports {
        let field=|name:&str|report[name].as_str().unwrap_or("-");
        let status=field("status");
        if status!="ok" { problems+=1; }
        lines.push([pad(field("id"),14),pad(field("pin"),21),pad(field("found"),21),
            pad(&text(language,status,&[]),9),report["message"].as_str().or_else(||report["location"].as_str()).unwrap_or("-").to_owned()].join(" "));
    }
    let count=problems.to_string();
    let total=reports.len().to_string();
    lines.push(if problems==0 {text(language,"clean",&[("count",&total)])} else {text(language,"drift",&[("count",&count),("total",&total)])});
    if let Some(running)=input["runtime"]["version"].as_str() {
        let pinned=reports.iter().find(|report|report["id"]=="bun").and_then(|report|report["pin"].as_str());
        lines.push(text(language,"running",&[("found",running),("path",input["runtime"]["path"].as_str().expect("validated runtime path")),("pin",pinned.unwrap_or("-"))]));
        if let Some(pinned)=pinned.filter(|pinned|!matches(running,pinned)) {
            lines.push(text(language,"runtime",&[("found",running),("pin",pinned)]));
        }
    }
    json!({"version":1,"exit":u8::from(problems!=0),"lines":lines})
}

fn run(input:impl Read) -> io::Result<Value> {
    let limit=policy()["maximumBytes"].as_u64().expect("authored request bound");
    let mut raw=String::new();
    input.take(limit+1).read_to_string(&mut raw)?;
    if raw.len() as u64>limit || REQUEST.validate_json(&raw).is_err() {
        return Err(io::Error::other("Bounded tool verification facts required"));
    }
    let input:Value=serde_json::from_str(&raw)?;
    if input["catalogue"]!=*CATALOGUE {
        return Err(io::Error::other("Tool verification catalogue differs from the selected checkout"));
    }
    Ok(render(&input))
}

/// 🚪️ Answers an internal complete report request without launching any tools.
pub fn try_run(arguments:&[std::ffi::OsString])->Option<i32> {
    if arguments.len()!=1||arguments[0]!=policy()["argument"].as_str()? { return None; }
    Some(match run(io::stdin().lock()).and_then(|report| serde_json::to_writer(io::stdout().lock(),&report).map_err(io::Error::other)) {
        Ok(())=>0,Err(error)=>{eprintln!("{error}");2},
    })
}

/// 🪪️ Supplies the current frontend to its captured tool-verification command.
pub fn configure(command:&mut Command,executable:&Path) {
    command.env(policy()["environment"].as_str().expect("authored tool verification environment"),executable);
}
