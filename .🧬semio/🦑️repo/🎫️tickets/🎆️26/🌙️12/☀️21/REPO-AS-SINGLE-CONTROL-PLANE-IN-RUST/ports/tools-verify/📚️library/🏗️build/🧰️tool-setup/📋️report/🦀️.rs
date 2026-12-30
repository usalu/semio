//! 📋️ Renders the captured verification facts from the caller's issued tool probes.

use serde_json::{json,Value};
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use std::{io::{self, Read},path::Path,process::Command,sync::LazyLock};

#[path = "native-probe.rs"]
pub mod native_probe;
#[path = "native-warm-setup.rs"]
pub mod native_warm_setup;

pub mod bounded;
pub mod chromium;
pub mod complete;

#[cfg(all(test, unix))]
#[path = "🧪️tests/native-outcomes.rs"]
mod native_outcome_tests;

#[cfg(test)]
#[path = "🧪️tests/native-version.rs"]
mod native_version_tests;

#[cfg(test)]
#[path = "🧪️tests/complete.rs"]
mod complete_tests;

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
enum VersionCapture { Semantic, Nightly, ReleaseInteger, Portable }

#[derive(Clone, Copy)]
struct VersionPattern<'a> {
    prefix: &'a str,
    line_start: bool,
    capture: VersionCapture,
}

impl<'a> VersionPattern<'a> {
    fn parse(expression: &'a str) -> Option<Self> {
        let policy = native_version();
        let binaryen = native_probe::packaged_policy("wasm-opt");
        if binaryen["pattern"] == expression {
            return Some(Self { prefix: binaryen["prefix"].as_str()?, line_start: false, capture: VersionCapture::ReleaseInteger });
        }
        let capture = policy["versionCapture"].as_str().expect("authored version capture");
        let portable = policy["portableCapture"].as_str().expect("authored portable capture");
        if let Some(prefix) = expression.strip_suffix(portable) {
            return Some(Self { prefix, line_start: false, capture: VersionCapture::Portable });
        }
        let nightly_capture = policy["runtimeProbe"]["rustup"]["nightlyCapture"].as_str().expect("authored nightly capture");
        let nightly = expression.ends_with(nightly_capture);
        let prefix = expression.strip_suffix(if nightly { nightly_capture } else { capture })?;
        let line_start = prefix.starts_with('^');
        let prefix = prefix.strip_prefix('^').unwrap_or(prefix);
        if (!line_start && prefix.is_empty()) || !prefix.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b' ' | b'-')) {
            return None;
        }
        Some(Self { prefix, line_start, capture: if nightly { VersionCapture::Nightly } else { VersionCapture::Semantic } })
    }

    fn find(self, output: &str) -> Option<&str> {
        fn capture<'b>(line: &'b str, pattern: VersionPattern<'_>) -> Option<&'b str> {
            let text = line.strip_prefix(pattern.prefix)?;
            match pattern.capture {
                VersionCapture::Semantic => version_at(text),
                VersionCapture::Nightly => nightly_at(text),
                VersionCapture::Portable => portable_at(text),
                VersionCapture::ReleaseInteger => {
                    let text = text.strip_prefix('_').unwrap_or(text);
                    let digits = text.bytes().take_while(u8::is_ascii_digit).count();
                    (digits > 0).then(|| &text[..digits])
                }
            }
        }
        if self.line_start {
            output.split(['\n', '\r', '\u{2028}', '\u{2029}']).find_map(|line| capture(line, self))
        } else {
            output.char_indices().find_map(|(start, _)| capture(&output[start..], self))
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

fn portable_at(text: &str) -> Option<&str> {
    let digits = |text: &str| text.bytes().take_while(u8::is_ascii_digit).count();
    let mut end = digits(text);
    for separator in ['.', 'p'] {
        let tail = text[end..].strip_prefix(separator)?;
        let count = digits(tail);
        if end == 0 || count == 0 { return None; }
        end += 1 + count;
    }
    Some(&text[..end])
}

fn nightly_at(text: &str) -> Option<&str> {
    let prefix = native_version()["runtimeProbe"]["rustup"]["nightlyPrefix"].as_str()?;
    let date = text.strip_prefix(prefix)?.as_bytes().get(..10)?;
    if date.iter().enumerate().any(|(index, byte)| {
        if matches!(index, 4 | 7) { *byte != b'-' } else { !byte.is_ascii_digit() }
    }) { return None; }
    text.get(..prefix.len() + date.len())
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

/// 🧰 The locator and custody family of an attested tool version probe.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Placement {
    Archive,
    Interpreter,
    Bun,
    Node,
    Rustup,
    Dotnet,
    PackagedRelease,
    ContentDigest,
    Chromium,
    NodeAddon,
    PrintToolchain,
    CargoInstalled,
    Script,
}

/// 🩹 An exact authored version row eligible for native verification.
pub struct VersionProbe {
    row: &'static Value,
    pattern: Option<VersionPattern<'static>>,
    placement: Placement,
}

impl VersionProbe {
    /// 🩺 Selects an exact version row with a supported provisioned locator.
    pub fn select(catalogue: &Value, id: &str) -> Option<Self> {
        let row = authored_row(id)?;
        let mut selected = catalogue["tools"].as_array()?.iter().filter(|row| row["id"] == id);
        if selected.next()? != row || selected.next().is_some() || catalogue["messages"] != TABLE["messages"] { return None; }
        let policy = native_version();
        let dotnet = &policy["runtimeProbe"]["dotnet"];
        if id == "dotnet" && row["probe"] == dotnet["probe"] && row["locate"] == dotnet["locators"]
            && row["pin"]["format"] == policy["pinFormat"] && row["pin"]["pointer"] == dotnet["pinPointer"] {
            return Some(Self { row, pattern: None, placement: Placement::Dotnet });
        }
        let hook = json!({"mode":"hook","arguments":[],"pattern":""});
        if id == "chromium" && row["probe"] == hook
            && row["locate"] == json!([chromium::policy()["locator"]])
            && row["pin"]["format"] == "rows" {
            return Some(Self { row, pattern: None, placement: Placement::Chromium });
        }
        let print = &policy["runtimeProbe"]["printToolchain"];
        if id == "tectonic" && row["probe"] == hook
            && row["locate"] == json!([print["locator"]]) && row["setup"]["verify"] == json!([print["verifyArgument"]])
            && row["pin"]["format"] == policy["pinFormat"] && row["pin"]["pointer"] == print["pinPointer"] {
            return Some(Self { row, pattern: None, placement: Placement::PrintToolchain });
        }
        let addon = &policy["runtimeProbe"]["nodeAddon"];
        if id == "node-native-core" && row["probe"] == hook
            && row["locate"] == json!([addon["locator"]]) && row["setup"]["verify"] == json!([addon["verifyArgument"]])
            && row["pin"]["format"] == "regex" {
            return Some(Self { row, pattern: None, placement: Placement::NodeAddon });
        }
        let digest = native_probe::packaged_policy("micromamba");
        if id == "micromamba" && row["probe"] == hook
            && row["locate"] == json!([digest["locator"]]) && row["setup"]["verify"] == json!([digest["verifyArgument"]])
            && row["pin"]["format"] == policy["pinFormat"] && row["pin"]["pointer"] == digest["pinPointer"] {
            return Some(Self { row, pattern: None, placement: Placement::ContentDigest });
        }
        let script = &policy["runtimeProbe"]["assistantScript"];
        if row["probe"] == hook && row["locate"] == json!([script["locator"]]) && row["setup"]["script"] == script["script"]
            && row["setup"]["verify"] == json!([script["verifyArgument"], id]) && row["pin"]["format"] == policy["pinFormat"] {
            return Some(Self { row, pattern: None, placement: Placement::Script });
        }
        if row["probe"]["mode"] != "version" { return None; }
        let locators = row["locate"].as_array()?.as_slice();
        let pin_format = &row["pin"]["format"];
        let placement = match locators {
            [locator] if pin_format == &policy["pinFormat"] && locator["kind"] == policy["locator"]["kind"]
                && locator["family"] == policy["locator"]["family"] && locator["tool"] == id => Placement::Archive,
            [locator] if pin_format == &policy["pinFormat"] && locator["kind"] == policy["interpreter"]["kind"] => Placement::Interpreter,
            [managed, path] if native_probe::supports_cargo_install(id, managed, path, &row["pin"]) => Placement::CargoInstalled,
            [locator] if pin_format == &policy["pinFormat"]
                && native_probe::supports_packaged_release(id, locator, &row["pin"], &row["probe"]) => Placement::PackagedRelease,
            [locator] if id == "bun" && pin_format == &policy["runtimeProbe"]["bun"]["pinFormat"]
                && locator == &policy["runtimeProbe"]["bun"]["locator"] && native_probe::supports_bun_pin(&row["pin"]) => Placement::Bun,
            [bootstrap, path] if id == "node" && pin_format == &policy["runtimeProbe"]["node"]["pinFormat"]
                && bootstrap["kind"] == policy["runtimeProbe"]["node"]["locatorKinds"][0]
                && path["kind"] == policy["runtimeProbe"]["node"]["locatorKinds"][1] => Placement::Node,
            [locator] if locator == &policy["runtimeProbe"]["rustup"]["locator"]
                && native_probe::supports_rustup_pin(id, &row["pin"]) => Placement::Rustup,
            _ => return None,
        };
        Some(Self { row, pattern: Some(VersionPattern::parse(row["probe"]["pattern"].as_str()?)?), placement })
    }

    /// 📜 Returns the attested setup declaration.
    pub fn row(&self) -> &'static Value { self.row }

    /// 🧭 Names the execution registration that owns this verification child.
    pub fn registry_owner(&self) -> &str {
        match self.placement {
            Placement::Archive | Placement::Bun | Placement::Node | Placement::Dotnet | Placement::PackagedRelease | Placement::ContentDigest | Placement::PrintToolchain => self.id(),
            Placement::Interpreter => native_version()["interpreter"]["registryOwner"].as_str().expect("authored interpreter owner"),
            Placement::Rustup => native_version()["runtimeProbe"]["rustup"]["registryOwner"].as_str().expect("authored Rustup owner"),
            Placement::CargoInstalled => native_probe::cargo_policy()["registryOwner"].as_str().expect("authored Cargo owner"),
            Placement::Chromium => chromium::policy()["registryOwner"].as_str().expect("authored Chromium owner"),
            Placement::NodeAddon => native_version()["runtimeProbe"]["nodeAddon"]["registryOwner"].as_str().expect("authored Node addon owner"),
            Placement::Script => native_version()["runtimeProbe"]["assistantScript"]["registryOwner"].as_str().expect("authored script owner"),
        }
    }

    /// 🔒 Whether the probe is a pinned Rustup query that cannot install anything: the registry mode is `none` and the arguments equal the authored read-only query of the tool.
    pub fn read_only_verification(&self, entry: &Value, arguments: &[String]) -> bool {
        let policy = &native_version()["runtimeProbe"]["rustup"];
        self.placement == Placement::Rustup
            && entry["capacity"]["mode"] == policy["registryMode"]
            && policy["readOnly"][self.id()].as_array().is_some_and(|query| {
                query.len() == arguments.len() && query.iter().zip(arguments).all(|(authored, argument)| authored.as_str() == Some(argument.as_str()))
            })
    }

    /// ⏱ How long one child of a probe may run before it is cancelled.
    pub fn probe_timeout(&self) -> std::time::Duration {
        std::time::Duration::from_millis(native_version()["probeTimeoutMilliseconds"].as_u64().expect("authored probe limit"))
    }

    /// ⌛️ Records a probe that did not answer within its limit.
    pub fn timed_out(&self, pin: &str, limit: std::time::Duration, language: &str) -> Report {
        let template = native_version()["timeoutMessage"][language].as_str().expect("authored timeout diagnostic");
        let message = fill(template, &[("tool", self.id()), ("seconds", &limit.as_secs().to_string())]);
        self.observe(Observation::ProbeFailed { pin, message: &message })
    }

    /// 🧭 Names the installation locator whose authority this row requires.
    pub fn placement(&self) -> Placement { self.placement }

    /// 👣 Returns the registered search name for a PATH-located probe.
    pub fn path_name(&self) -> Option<&str> {
        self.path_locator()?["names"][0].as_str()
    }

    fn path_locator(&self) -> Option<&Value> {
        match self.placement {
            Placement::Node | Placement::Dotnet | Placement::CargoInstalled => Some(&self.row["locate"][1]),
            Placement::Rustup => Some(&self.row["locate"][0]),
            _ => None,
        }
    }

    /// 🛡 Configures the read-only Rustup environment required by its verification probe.
    pub fn configure_child(&self, command: &mut Command) {
        if self.placement != Placement::Rustup { return; }
        let policy = &native_version()["runtimeProbe"]["rustup"]["environment"];
        command.envs(policy.as_object().expect("authored Rustup environment").iter()
            .map(|(key, value)| (key, value.as_str().expect("authored environment value"))));
    }

    /// 📌 Records a failed read of the authored version pin.
    pub fn pin_unavailable(&self, language: Option<&str>, file: &str) -> Report {
        let id = self.id();
        let message = text(language, "pinfile", &[("tool", id), ("file", file)]);
        Report(json!({"id":id,"pin":"-","status":"failed","message":message}))
    }

    /// 🧩 Returns the authored completeness declaration of an installed copy that must hold more than its name.
    pub fn completeness(&self) -> Option<&'static Value> {
        self.row.get("complete").filter(|_| self.placement == Placement::Rustup)
    }

    /// 🧾 Records one owned version observation.
    pub fn observe(&self, observation: Observation<'_>) -> Report {
        let id = self.id();
        Report(match observation {
            Observation::Missing { pin } => json!({"id":id,"pin":pin,"status":"missing"}),
            Observation::Hook { pin, refusal: None } => json!({"id":id,"pin":pin,"found":pin,"status":"ok","location":self.row["setup"]["script"]}),
            Observation::Hook { pin, refusal: Some(message) } => json!({"id":id,"pin":pin,"status":"missing","message":message}),
            Observation::Browser { pin, location } =>
                json!({"id":id,"pin":pin,"found":pin,"status":"ok","location":location}),
            Observation::Digest { pin, verified: true } | Observation::Addon { pin, absent: None, .. } |
                Observation::Print { pin, verified: true, .. } =>
                json!({"id":id,"pin":pin,"found":pin,"status":"ok","location":self.row["setup"]["script"]}),
            Observation::Addon { pin, absent: Some(path), language } => {
                let absent = native_version()["runtimeProbe"]["nodeAddon"]["unavailable"][language].as_str().expect("authored addon diagnostic");
                json!({"id":id,"pin":pin,"status":"missing","message":fill(absent,&[("file",path)])})
            }
            Observation::Digest { pin, verified: false } => json!({"id":id,"pin":pin,"status":"missing","message":native_probe::packaged_policy(id)["unavailable"]}),
            Observation::AddonUnavailable { pin, language } =>
                json!({"id":id,"pin":pin,"status":"missing","message":native_version()["runtimeProbe"]["nodeAddon"]["observationFailed"][language]}),
            Observation::Print { pin, verified: false, message } => json!({"id":id,"pin":pin,"status":"missing","message":message}),
            Observation::Incomplete { pin, path, missing, language } => {
                let message = text(language, "incomplete", &[("tool", id), ("pin", pin), ("missing", missing)]);
                json!({"id":id,"pin":pin,"found":pin,"status":"missing","location":path,"message":message})
            }
            Observation::ProbeFailed { pin, message } => json!({"id":id,"pin":pin,"status":"failed","message":message}),
            Observation::Captured { pin, path, output } => match self.pattern {
                Some(pattern) => version_verdict(id, pattern, pin, path, output),
                None => {
                    let found = native_probe::listed_dotnet_pin(pin, output);
                    let status = if found.is_some() { "ok" } else { "differs" };
                    json!({"id":id,"pin":pin,"found":found,"status":status,"location":path})
                }
            },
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
    Hook { pin: &'a str, refusal: Option<&'a str> },
    Browser { pin: &'a str, location: &'a str },
    Digest { pin: &'a str, verified: bool },
    Addon { pin: &'a str, absent: Option<&'a str>, language: &'a str },
    AddonUnavailable { pin: &'a str, language: &'a str },
    Print { pin: &'a str, verified: bool, message: &'a str },
    ProbeFailed { pin: &'a str, message: &'a str },
    Incomplete { pin: &'a str, path: &'a str, missing: &'a str, language: Option<&'a str> },
    Captured { pin: &'a str, path: &'a str, output: &'a str },
}

/// 🗒 A resolved row with its verification outcome.
pub struct Report(Value);

/// 🔖 Verification verdict and complete public report lines.
pub struct Verification {
    pub exit: i32,
    pub lines: Vec<String>,
}

impl Report {
    /// 🟢 Whether the observed copy matches its pin.
    pub fn passed(&self) -> bool { self.0["status"] == "ok" }
}

/// 📶️ One line of progress: how many probes are done and the row of the one that just finished.
pub fn progress_line(language: Option<&str>, report: &Report, done: usize, total: usize) -> String {
    format!("{done}/{total} {}", row_line(language, &report.0))
}

fn row_line(language: Option<&str>, report: &Value) -> String {
    let field=|name:&str|report[name].as_str().unwrap_or("-");
    [pad(field("id"),14),pad(field("pin"),21),pad(field("found"),21),
        pad(&text(language,field("status"),&[]),9),report["message"].as_str().or_else(||report["location"].as_str()).unwrap_or("-").to_owned()].join(" ")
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
        if report["status"]!="ok" { problems+=1; }
        lines.push(row_line(language,report));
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
