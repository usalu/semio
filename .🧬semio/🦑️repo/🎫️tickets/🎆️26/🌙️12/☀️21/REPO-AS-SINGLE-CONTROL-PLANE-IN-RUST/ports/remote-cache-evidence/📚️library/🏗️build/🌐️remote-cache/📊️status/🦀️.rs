//! 📊️ Owns the public remote-cache status parser, physical inventory and presentation.
#[path = "../🧹️collector/📊️usage/🦀️.rs"]
mod usage;

use semio_framework_pack_json::{self as json, JsonMemberPolicy, Value};
use semio_framework_schema_validator::{OwnedJsonSchemaValidator, ValidationControl};
use std::io::{self, Read};
use std::path::{Component, Path, PathBuf};
use std::sync::LazyLock;
use std::time::Duration;

const TEXTS: &str = include_str!("../📖️texts/🔣️.json");
const POLICY: &str = include_str!("../../🔣️policy.json");
const SCHEMA: &str = include_str!("../../🏃️execution/🧬️schema/🌐️remote-cache.json");
const OBSERVATION: &str = include_str!("🔣️observation.json");

fn parse(bytes: &[u8]) -> Result<Value, String> {
    json::parse_bytes(bytes, JsonMemberPolicy::Reject).map_err(|error| error.to_string())
}

static MESSAGES: LazyLock<Value> = LazyLock::new(|| parse(TEXTS.as_bytes()).unwrap());
static BUILD_POLICY: LazyLock<Value> = LazyLock::new(|| parse(POLICY.as_bytes()).unwrap());
static LIMITS: LazyLock<Value> = LazyLock::new(|| parse(OBSERVATION.as_bytes()).unwrap());
static VALIDATOR: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| definition_validator("Status"));

/// 🧬️ The validator of one definition of the remote-cache schema with the definitions it refers to.
pub fn definition_validator(root: &str) -> OwnedJsonSchemaValidator {
    let schema = parse(SCHEMA.as_bytes()).unwrap();
    let definitions = schema["definitions"].as_object().unwrap();
    let mut pending = vec![root.to_owned()];
    let mut selected = json::Object::new();
    while let Some(name) = pending.pop() {
        if selected.contains_key(&name) { continue; }
        let definition = definitions.get(&name).expect("remote-cache schema reference");
        schema_references(definition, &mut pending);
        selected.insert(name,definition.clone());
    }
    OwnedJsonSchemaValidator::compile_value(&object([
        ("definitions",Value::Object(selected)), ("$ref",format!("#/definitions/{root}").into()),
    ])).expect("authored remote-cache schema")
}
const LANGUAGES: [&str; 2] = ["en", "de"];

fn object<const N: usize>(fields: [(&str, Value); N]) -> Value {
    Value::Object(fields.into_iter().map(|(key, value)| (key.to_owned(), value)).collect())
}

fn schema_references(value: &Value, found: &mut Vec<String>) {
    if let Some(fields) = value.as_object() {
        for (name, nested) in fields.iter() {
            if name == "$ref" {
                let reference = nested.as_str().and_then(|value|value.strip_prefix("#/definitions/")).expect("local status schema reference");
                found.push(reference.split('/').next().unwrap().to_owned());
            } else {
                schema_references(nested,found);
            }
        }
    } else if let Some(sequence) = value.as_array() {
        for nested in sequence { schema_references(nested,found); }
    }
}

fn text(language: &str, key: &str, values: &[(&str, &str)]) -> String {
    let template = MESSAGES["messages"][key][language].as_str().expect("remote-cache text");
    let mut result = String::new();
    let mut rem = template;
    while let Some((before, after)) = rem.split_once('{') {
        result.push_str(before);
        let (name, tail) = after.split_once('}').expect("closed message variable");
        result.push_str(values.iter().find(|(field, _)| *field == name).expect("message variable").1);
        rem = tail;
    }
    result.push_str(rem);
    result
}

fn both(key: &str, values: &[(&str, &str)]) -> String {
    LANGUAGES.map(|language| text(language, key, values)).join("\n")
}

/// 🧭️ A remote-cache status operation independent of transport and platform.
#[derive(Debug)]
pub struct Arguments {
    pub directory: Option<String>,
    pub language: Option<String>,
    pub text: bool,
}

impl Arguments {
    pub fn parse(arguments: &[String]) -> Result<Self, String> {
        let mut result = Self { directory: None, language: None, text: false };
        let mut words = arguments.iter().map(String::as_str);
        let mut seen = std::collections::HashSet::new();
        while let Some(word) = words.next() {
            let (name, value) = word.split_once('=').map_or((word, None), |(key,value)| (key, Some(value)));
            if seen.contains(name) { return Err(both("error.repeated", &[("option", name)])); }
            match name {
                "--directory" | "--language" => {
                    let value = value.or_else(|| words.next()).filter(|value| !value.is_empty() && !value.starts_with("--"))
                        .ok_or_else(|| both("error.value", &[("option", name)]))?;
                    if name == "--directory" { result.directory = Some(value.to_owned()); }
                    else { result.language = Some(value.to_owned()); }
                }
                "--text" if value.is_none() => result.text = true,
                _ => return Err(both("error.option", &[("operation", "status"), ("option", word)])),
            }
            seen.insert(name);
        }
        Ok(result)
    }
}

/// 🔧️ Consumes shared build selectors before the status domain reads its own flags.
pub fn arguments(prefix: &[String], tail: &[String], env: impl Fn(&str) -> Option<String>) -> Result<Arguments, String> {
    let mut tool = env("SEMIO_BUILD_TOOL");
    let mut workers = env("SEMIO_BUILD_WORKERS");
    let mut graph = env("SEMIO_BUILD_GRAPH_POLICY");
    let mut options = Vec::new();
    let mut words = prefix.iter().chain(tail).peekable();
    while let Some(word) = words.next() {
        let (name, value) = word.split_once('=').map_or((word.as_str(),None), |(name,value)| (name,Some(value)));
        let destination = match name {
            "--tool" => &mut tool,
            "--workers" => &mut workers,
            "--graph-policy" => &mut graph,
            "--" => { options.push(word.clone());options.extend(words.cloned());break; }
            _ => {
                options.push(word.clone());
                if value.is_none() && matches!(name,"--language"|"--directory") && words.peek().is_some_and(|word| !word.starts_with("--")) {
                    options.push(words.next().unwrap().clone());
                }
                continue;
            }
        };
        *destination = Some(value.map(str::to_owned).or_else(|| words.next().cloned()).unwrap_or_default());
    }
    if let Some(graph) = graph.filter(|graph| !matches!(graph.as_str(),"fresh"|"current")) {
        return Err(format!("Graph policy fresh or current required: {graph}"));
    }
    if let Some(tool) = tool {
        const BACKENDS: &str = include_str!("../../🔌️backends/📋️registry/🔣️.json");
        let registry = parse(BACKENDS.as_bytes()).expect("build backend registry");
        let choices = registry["backends"].as_array().unwrap().iter().map(|row| row["id"].as_str().unwrap()).collect::<Vec<_>>();
        if !choices.contains(&tool.as_str()) {
            let choices = choices.join("|");
            return Err(format!("Unknown build tool: {tool} ({choices})\nUnbekanntes Build-Werkzeug: {tool} ({choices})"));
        }
    }
    if let Some(workers) = workers.filter(|workers| !matches!(workers.as_str(),""|"on"|"off")) {
        return Err(format!("Worker switch must be on or off: {workers}"));
    }
    Arguments::parse(&options)
}

/// 🧱️ The existing observer is limited to one redacted frame and one deadline.
pub fn observation_bounds() -> (usize, Duration) {
    (LIMITS["maximumFrameBytes"].as_u64().unwrap() as usize + 1,
     Duration::from_secs(LIMITS["maximumSeconds"].as_u64().unwrap()))
}

/// 🧹️ Reads the selected local cache directory without opening any remote connection.
pub fn scan(root: &Path, args: &Arguments, mut checkpoint: impl FnMut() -> io::Result<()>) -> io::Result<Value> {
    let policy = &BUILD_POLICY["remoteCache"]["server"];
    let default = policy["directory"].as_str().expect("remote-cache directory");
    let asked = Path::new(args.directory.as_deref().unwrap_or(default));
    let directory = if asked.is_absolute() { asked.to_path_buf() }
        else { root.join(asked).components().fold(PathBuf::new(), |mut path, part| {
            match part { Component::ParentDir => { path.pop(); }, part => path.push(part) }
            path
        }) };
    checkpoint()?;
    Ok(usage::scan(&directory.join("v1"), |_| checkpoint())?.map_or(Value::Null, |row| object([
        ("directory", directory.to_string_lossy().as_ref().into()),
        ("entries", row.entries.into()), ("bytes", row.bytes.into()), ("maximumBytes", policy["sizing"]["maximumBytes"].clone()),
    ])))
}

/// 📭️ Proves that the pinned policy and checkout have no endpoint or fleet registration to refresh.
pub fn local_only(policy: &Path, routing: [&Path; 2], environment: impl Fn(&str) -> Option<std::ffi::OsString>) -> bool {
    let policy_settings = &BUILD_POLICY["remoteCache"];
    let name = policy_settings["environment"]["endpoint"].as_str().expect("authored remote-cache endpoint selector");
    if environment(name).is_some_and(|value|!value.is_empty()) || !policy_settings["defaults"]["endpoint"].is_null() {
        return false;
    }
    if !routing.iter().all(|path| matches!(std::fs::symlink_metadata(path),Err(error) if error.kind()==io::ErrorKind::NotFound)) {
        return false;
    }
    if !std::fs::symlink_metadata(policy).is_ok_and(|metadata|metadata.is_file()) { return false; }
    let Ok(file) = std::fs::File::open(policy) else { return false; };
    let mut bytes = Vec::new();
    file.metadata().is_ok_and(|metadata|metadata.is_file()&&metadata.len()==POLICY.len() as u64)
        && file.take(POLICY.len() as u64+1).read_to_end(&mut bytes).is_ok() && bytes==POLICY.as_bytes()
}

fn fields_match(value: &Value, fields: &Value) -> bool {
    value.as_object().zip(fields.as_array()).is_some_and(|(value, fields)| {
        value.len() == fields.len() && fields.iter().all(|field| value.contains_key(field.as_str().unwrap()))
    })
}

fn utc_hour(millis: u64) -> Option<String> {
    if millis > 8_640_000_000_000_000 { return None; }
    let seconds = (millis / 1000) as i64;
    let (year, month, day) = semio_framework_repo_metrics::civil_from_unix(seconds);
    let hour = seconds / 3600 % 24;
    let iso = if year <= 9999 { format!("{year:04}-{month:02}-{day:02}T{hour:02}") }
        else { format!("+{year:06}-{month:02}-{day:02}T{hour:02}") };
    Some(format!("{}:00Z", &iso[..13]))
}

fn divergence_hours(server: &Value) -> Result<Value, String> {
    let labels = server["divergences"]["hourly"].as_array();
    let result = labels.into_iter().flatten().map(|row| {
        let hour = row["hour"].as_u64().and_then(utc_hour).ok_or("Invalid divergence hour")?;
        let mut kinds: Vec<_> = row["byKind"].as_object().ok_or("Invalid divergence kinds")?.iter().collect();
        kinds.sort_unstable_by(|(left, _), (right, _)| left.encode_utf16().cmp(right.encode_utf16()));
        let kinds = kinds.iter().map(|(name,count)| format!("{name} {}", json::to_string(count))).collect::<Vec<_>>().join(", ");
        let count = json::to_string(&row["count"]);
        let values = [("hour", hour.as_str()), ("count", count.as_str()), ("kinds", kinds.as_str())];
        Ok(object([("hour",row["hour"].clone()),("count",row["count"].clone()),("byKind",row["byKind"].clone()),
            ("text",object(LANGUAGES.map(|id| (id, text(id, "status.divergences.hour", &values).into()))))]))
    }).collect::<Result<Vec<_>, String>>()?;
    Ok(Value::Array(result))
}

fn probe_access(probes: &mut [Value]) -> Result<Value, String> {
    let mut confirmed = !probes.is_empty();
    let mut denied = false;
    for probe in probes {
        let access = match probe["status"].as_u64() {
            Some(200 | 404) => Value::from(true),
            Some(401 | 403) => { denied = true; Value::from(false) }
            _ => Value::Null,
        };
        confirmed &= access.as_bool() == Some(true);
        probe.as_object_mut().ok_or("Remote-cache probe object required")?.insert("authorized", access);
    }
    Ok(if denied { false.into() } else if confirmed { true.into() } else { Value::Null })
}

/// 🧾️ Composes the closed status from independent local and credentialed observations.
pub fn report(frame: &[u8], store: Value, cancelled: &dyn Fn() -> bool) -> Result<Value, String> {
    let observation = parse(frame)?;
    let configured = observation["configured"].as_bool().ok_or("Remote-cache configuration flag required")?;
    let fields = if configured { &LIMITS["configuredFields"] } else { &LIMITS["unconfiguredFields"] };
    if observation["version"].as_u64() != Some(1) || !fields_match(&observation, fields) {
        return Err("Closed remote-cache observation required".into());
    }
    if !configured { return Ok(unconfigured_report(store)); }
    let select = |name: &str| observation[name].clone();
    let mut status = object([
        ("version",1u64.into()), ("configured",true.into()), ("contract",select("contract")),
        ("effectiveUpload",(observation["contract"]["upload"].as_bool() == Some(true) && observation["contract"]["access"].as_str() == Some("read-write")).into()),
        ("token",select("token")), ("renderings",select("renderings")), ("probes",select("probes")), ("server",select("server")), ("serverFault",Value::Null),
    ]);
    {
        let fault = &observation["serverFault"];
        let server = &observation["server"];
        if server.is_null() == fault.is_null() { return Err("Exactly one server observation or fault is required".into()); }
        if !fault.is_null() {
            let reason = fault["reason"].as_str().ok_or("Server fault reason required")?;
            let sealed = matches!(reason,"server-key-unknown"|"sealed-refused") && fault["status"].as_i64() == Some(503);
            if (!sealed && !matches!(reason,"unreachable"|"denied"|"unsupported"|"failed"|"malformed"))
                || fault.as_object().is_none_or(|fields| fields.len() != 2 || !fields.contains_key("status")) {
                return Err("Closed server fault required".into());
            }
            let code = fault["status"].as_i64().unwrap_or(0).to_string();
            status.as_object_mut().unwrap().insert("serverFault", object([("reason",reason.into()),("status",fault["status"].clone()),
                ("message",both(&format!("status.fault.{reason}"), &[("status",&code)]).into())]));
        }
        status.as_object_mut().unwrap().insert("divergenceHours", divergence_hours(server)?);
    }
    let fields = status.as_object_mut().unwrap();
    fields.insert("store", store);
    fields.insert("resolution",select("resolution"));
    let remote = {
        let server = &observation["server"];
        let mut probes = observation["probes"].as_array().ok_or("Remote-cache probes required")?.to_vec();
        let authorised = probe_access(&mut probes)?;
        let reachable = probes.iter().any(|probe| probe["reachable"].as_bool() == Some(true));
        fields.insert("probes", Value::Array(probes));
        let sum = |field: &str| server["counters"].as_object().map_or(Value::Null, |rows|
            rows.iter().filter_map(|(_, row)| row[field].as_u64()).fold(0u64,u64::saturating_add).into());
        object([
            ("endpoint",observation["contract"]["endpoint"].clone()),
            ("reachable",reachable.into()),
            ("authorised",authorised),
            ("entries",server["entries"].clone()), ("bytes",server["bytes"].clone()), ("maximumBytes",server["maximumBytes"].clone()),
            ("hits",sum("hits")), ("misses",sum("misses")), ("fleetGeneration",observation["resolution"]["factsGeneration"].clone()),
        ])
    };
    fields.insert("remote",remote);
    VALIDATOR.validate_value_observing(&status,&ValidationControl::default(),cancelled).map_err(|error|error.to_string())?;
    Ok(status)
}

/// 📋️ Constructs the closed off-state entirely from the typed local scan.
pub fn unconfigured_report(store: Value) -> Value {
    object([
        ("version",1u64.into()),("configured",false.into()),("contract",Value::Null),
        ("effectiveUpload",false.into()),("token",Value::Null),("renderings",Value::Null),
        ("probes",Value::Null),("server",Value::Null),("serverFault",Value::Null),("store",store),
        ("resolution",Value::Null),("remote",Value::Null),
    ])
}

fn number(value: f64) -> String { value.to_string() }
fn rounded(value: f64) -> f64 { (value + 0.5).floor() }
fn format_bytes(mut value: f64) -> String {
    if value < 1024.0 { return format!("{} B", number(value)); }
    let mut units = ["KiB","MiB","GiB","TiB"].into_iter();
    let mut unit = units.next().unwrap();
    value /= 1024.0;
    for next in units {
        if value < 1024.0 { break; }
        value /= 1024.0;
        unit = next;
    }
    if value.fract() * 8.0 % 2.0 == 1.0 { value = value.next_up(); }
    format!("{value:.2} {unit}")
}

fn status_text(language: &str, server: &Value) -> Vec<String> {
    let t = |key, fields: &[(&str, &str)]| text(language,key,fields);
    let row = &server["retained"];
    let mut lines = Vec::new();
    let capacity = &server["casCapacity"];
    if let (Some(free), Some(reserve)) = (capacity["freeBytes"].as_u64(), capacity["reserveBytes"].as_u64()) {
        let key = if free < reserve { "status.text.cas-short" } else { "status.text.cas-room" };
        lines.push(t(key,&[("free",&format_bytes(free as f64)),("reserve",&format_bytes(reserve as f64)),
            ("margin",&format_bytes(free.abs_diff(reserve) as f64))]));
    }
    if row.is_null() {
        lines.push(t("status.text.none",&[]));
        return lines;
    }
    let n = |field: &str| row[field].as_f64().expect("closed retention number");
    let display = |field: &str, transform: fn(f64) -> String| row[field].as_f64().map_or_else(|| "-".into(),transform);
    let share = row["presentShare"].as_f64().map(|value| rounded(value*1000.0)/10.0);
    let render_share = share.map_or_else(|| "-".into(), number);
    let mut reasons = row["drops"].as_object().unwrap().iter().filter(|(_,count)| count.as_u64().is_some_and(|count| count > 0))
        .map(|(key,count)| format!("{key} {}",json::to_string(count))).collect::<Vec<_>>().join(", ");
    if reasons.is_empty() { reasons=t("status.text.nothing",&[]); }
    let funded = display("fundedHours", |value| number(rounded(value*10.0)/10.0));
    lines.extend([
        t("status.text.puts",&[("hours",&number(rounded(n("windowSeconds")/3600.0))),("puts",&number(n("puts"))),
            ("bytes",&format_bytes(n("putBytes"))),("present",&number(n("present"))),("share",&render_share)]),
        t("status.text.drops",&[("reasons",&reasons),("age",&display("medianAgeMilliseconds",|value|format!("{} h", number(rounded(value/360000.0)/10.0))))]),
        t("status.text.funded",&[("funded",&funded),("target",&number(n("targetHours"))),("rate",&format_bytes(n("bytesPerHour"))),
            ("need",&format_bytes(n("needBytes"))),("bound",&display("boundBytes",format_bytes))]),
    ]);
    if let Some(bytes) = server["blobs"]["heldSharedBytes"].as_f64() { lines.push(t("status.text.shared",&[("bytes",&format_bytes(bytes))])); }
    let threshold = BUILD_POLICY["remoteCache"]["server"]["retention"]["warnBelowPercent"].as_f64().unwrap();
    if share.is_some_and(|share| share < threshold) {
        lines.push(t("status.text.warn",&[("share",&render_share),("threshold",&number(threshold))]));
    }
    if row["fundedBelowMinimum"].as_bool() == Some(true) {
        lines.push(t("status.text.unfunded",&[("funded",&funded),("minimum",&number(rounded(n("minimumAgeSeconds")/360.0)/10.0))]));
    }
    lines
}

/// ⏳️ Gives each long observation an explicit localized progress signal.
pub fn progress(observing: bool, language: Option<&str>) -> String {
    let key = if observing { "status.progress.observe" } else { "status.progress.scan" };
    match language {
        Some(id) if LANGUAGES.contains(&id) => text(id, key, &[]),
        _ => both(key, &[]),
    }
}

/// 💬️ Generates the localized prefix and full machine-readable document.
pub fn render(status: &Value, args: &Arguments, selected_language: Option<&str>) -> Result<String, String> {
    let mut output = String::new();
    if args.text && status["configured"].as_bool() == Some(true) {
        if let Some(language) = args.language.as_deref() {
            if !LANGUAGES.contains(&language) { return Err(both("error.language",&[("language",language)])); }
        }
        let chosen = args.language.as_deref().or(selected_language);
        for id in LANGUAGES.into_iter().filter(|id| chosen.is_none_or(|selection| *id == selection)) {
            let fault = &status["serverFault"];
            let lines = if let Some(reason) = fault["reason"].as_str() {
                let code = fault["status"].as_i64().unwrap_or(0).to_string();
                vec![text(id,&format!("status.fault.{reason}"),&[("status",&code)])]
            } else {
                status_text(id,&status["server"])
            };
            for line in lines { output.push_str(&line); output.push('\n'); }
        }
    }
    output.push_str(&json::to_string_pretty(status));
    output.push('\n');
    Ok(output)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
