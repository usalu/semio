//! 📋️ Renders the captured verification facts from the caller's issued tool probes.

use serde_json::{json,Value};
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use std::{io::{self, Read},path::Path,process::Command,sync::LazyLock};

#[path = "native-archive.rs"]
pub mod native_archive;

#[cfg(test)]
#[path = "🧪️tests/native-version.rs"]
mod native_version_tests;

static CONTRACT: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🧬️schema/🔣️.json")).expect("authored verification report schema"));
static TABLE: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../🔣️.json")).expect("authored tool table"));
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
    let one=|language:&str|fill(TABLE["messages"]["texts"][key][language].as_str().expect("authored verification text"),fields);
    language.map_or_else(||TABLE["messages"]["languages"].as_array().expect("authored languages").iter()
        .map(|language|one(language.as_str().expect("authored language"))).collect::<Vec<_>>().join(" / "),one)
}

fn pad(value:&str,width:usize) -> String {
    let mut result=String::from(value);
    result.extend(std::iter::repeat_n(' ',width.saturating_sub(value.encode_utf16().count())));
    result
}

fn matches(found:&str,pin:&str) -> bool { found==pin||found.strip_prefix(pin).is_some_and(|tail|tail.starts_with('.')) }

#[derive(Clone, Copy)]
struct VersionPattern<'a> {
    prefix: &'a str,
    line_start: bool,
}

impl<'a> VersionPattern<'a> {
    fn parse(expression: &'a str) -> Option<Self> {
        let capture = native_version()["versionCapture"].as_str().expect("authored version capture");
        let prefix = expression.strip_suffix(capture)?;
        let line_start = prefix.starts_with('^');
        let prefix = prefix.strip_prefix('^').unwrap_or(prefix);
        if (!line_start && prefix.is_empty()) || !prefix.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b' ' | b'-')) {
            return None;
        }
        Some(Self { prefix, line_start })
    }

    fn find(self, output: &str) -> Option<&str> {
        fn capture<'b>(line: &'b str, prefix: &str) -> Option<&'b str> {
            version_at(line.strip_prefix(prefix)?)
        }
        if self.line_start {
            output.split(['\n', '\r', '\u{2028}', '\u{2029}']).find_map(|line| capture(line, self.prefix))
        } else {
            output.char_indices().find_map(|(start, _)| capture(&output[start..], self.prefix))
        }
    }
}

fn version_at(version: &str) -> Option<&str> {
    let mut end = 0;
    for part in 0..3 {
        let digits = version[end..].bytes().take_while(u8::is_ascii_digit).count();
        if digits == 0 { return None; }
        end += digits;
        if part != 2 {
            if version.as_bytes().get(end) != Some(&b'.') { return None; }
            end += 1;
        }
    }
    Some(&version[..end])
}

fn go_report(probe: &Value) -> Option<Value> {
    let row = authored_row("go")?;
    if *row != probe["policy"] { return None; }
    let pattern = VersionPattern::parse(row["probe"]["pattern"].as_str()?)?;
    Some(version_verdict("go", pattern, probe["pin"].as_str()?, probe["location"].as_str()?, probe["output"].as_str()?))
}

fn version_verdict(id: &str, pattern: VersionPattern<'_>, pin: &str, path: &str, output: &str) -> Value {
    let found = pattern.find(output);
    let status = found.map_or("failed", |version| if matches(version, pin) { "ok" } else { "differs" });
    json!({"id":id,"pin":pin,"found":found,"status":status,"location":path})
}

fn authored_row(id: &str) -> Option<&'static Value> {
    TABLE["tools"].as_array()?.iter().find(|row| row["id"] == id)
}

/// 🧰 An exact authored version row eligible for the native archive verifier.
pub struct VersionProbe {
    row: &'static Value,
    pattern: VersionPattern<'static>,
}

impl VersionProbe {
    /// 🩺 Selects an exact version row with a single native archive locator.
    pub fn select(catalogue: &Value, id: &str) -> Option<Self> {
        let row = authored_row(id)?;
        let mut selected = catalogue["tools"].as_array()?.iter().filter(|row| row["id"] == id);
        if selected.next()? != row || selected.next().is_some() || catalogue["messages"] != TABLE["messages"]
            || row["pin"]["format"] != native_version()["pinFormat"] || row["probe"]["mode"] != "version" { return None; }
        let [locator] = row["locate"].as_array()?.as_slice() else { return None; };
        let policy = &native_version()["locator"];
        if locator["kind"] != policy["kind"] || locator["family"] != policy["family"] || locator["tool"] != id { return None; }
        Some(Self { row, pattern: VersionPattern::parse(row["probe"]["pattern"].as_str()?)? })
    }

    /// 📜 Returns the attested setup declaration.
    pub fn row(&self) -> &'static Value { self.row }

    /// 📌 Records a failed read of the authored version pin.
    pub fn pin_unavailable(&self, language: Option<&str>, file: &str) -> Report {
        let id = self.id();
        let message = text(language, "pinfile", &[("tool", id), ("file", file)]);
        Report(json!({"id":id,"pin":"-","status":"failed","message":message}))
    }

    /// 🧾 Records one owned version observation.
    pub fn observe(&self, observation: Observation<'_>) -> Report {
        let id = self.id();
        Report(match observation {
            Observation::Missing { pin } => json!({"id":id,"pin":pin,"status":"missing"}),
            Observation::ProbeFailed { pin, message } => json!({"id":id,"pin":pin,"status":"failed","message":message}),
            Observation::Captured { pin, path, output } => version_verdict(id, self.pattern, pin, path, output),
        })
    }

    fn id(&self) -> &str { self.row["id"].as_str().expect("attested tool ID") }
}

/// 🔠 Languages declared by the tool verification catalogue.
pub fn languages() -> &'static [Value] {
    TABLE["messages"]["languages"].as_array().expect("authored verification languages")
}

/// 🧬 Native version verifier grammar and capture policy.
pub fn native_version() -> &'static Value {
    &CONTRACT["definitions"]["NativeVersion"]["const"]
}

/// 📝 Terminal observations for a located version probe.
pub enum Observation<'a> {
    Missing { pin: &'a str },
    ProbeFailed { pin: &'a str, message: &'a str },
    Captured { pin: &'a str, path: &'a str, output: &'a str },
}

/// 🗒 A resolved row with its verification outcome.
pub struct Report(Value);

/// 🔖 Verification verdict and complete public report lines.
pub struct Verification {
    pub exit: i32,
    pub lines: Vec<String>,
}

/// 🖨 Renders the public report from the ordered owned observations.
pub fn render_native(language: Option<&str>, reports: Vec<Report>) -> Verification {
    let reports = reports.into_iter().map(|Report(value)| value).collect::<Vec<_>>();
    let mut rendered = render_lines(language, &Value::Null, &reports);
    let one = |lang:&str| native_version()["runtime"][lang].as_str().expect("authored native runtime label");
    rendered.lines.push(language.map_or_else(|| languages().iter().map(|lang| one(lang.as_str().expect("authored language"))).collect::<Vec<_>>().join(" / "), |lang| one(lang).to_owned()));
    rendered
}

fn render_lines(language:Option<&str>, runtime:&Value, reports:&[Value]) -> Verification {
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
    if let Some(running)=runtime["version"].as_str() {
        let pinned=reports.iter().find(|report|report["id"]=="bun").and_then(|report|report["pin"].as_str());
        lines.push(text(language,"running",&[("found",running),("path",runtime["path"].as_str().expect("validated runtime path")),("pin",pinned.unwrap_or("-"))]));
        if let Some(pinned)=pinned.filter(|pinned|!matches(running,pinned)) {
            lines.push(text(language,"runtime",&[("found",running),("pin",pinned)]));
        }
    }
    Verification { exit: i32::from(problems != 0), lines }
}

fn render(input:&Value, reports:&[Value]) -> Value {
    let Verification { exit, lines } = render_lines(input["language"].as_str(), &input["runtime"], reports);
    json!({"version":1,"exit":exit,"lines":lines})
}

fn run(input:impl Read) -> io::Result<Value> {
    let limit=policy()["maximumBytes"].as_u64().expect("authored request bound");
    let mut raw=String::new();
    input.take(limit+1).read_to_string(&mut raw)?;
    if raw.len() as u64>limit || REQUEST.validate_json(&raw).is_err() {
        return Err(io::Error::other("Bounded tool verification facts required"));
    }
    let input:Value=serde_json::from_str(&raw)?;
    if input["catalogue"] != TABLE["messages"] {
        return Err(io::Error::other("Tool verification catalogue differs from the selected checkout"));
    }
    if let Some(reports) = input["reports"].as_array() {
        return Ok(render(&input, reports));
    }
    let report = go_report(&input["goProbe"])
        .ok_or_else(|| io::Error::other("Go verification policy differs from the selected checkout"))?;
    Ok(render(&input, &[report]))
}

/// 🚪️ Answers an internal report from issued verification observations without launching a tool.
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
