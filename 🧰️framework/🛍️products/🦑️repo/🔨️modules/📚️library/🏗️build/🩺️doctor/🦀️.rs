//! 🩺️ The pure core of repo doctor: closed contract constants, policy, rule catalogue, texts and command text helpers; analysis, report rendering and arguments live in the sibling folders.
//! @see ./🧬️schema/🔣️.json

pub use semio_framework_io_ordered_json::Json;
use semio_framework_schema_validator::PatternMatcher;
use std::sync::LazyLock;

#[path = "🧮️analysis/🦀️.rs"]
pub mod analysis;
#[path = "⌨️command/🧷️arguments/🦀️.rs"]
pub mod arguments;
#[path = "🔤️capture/🦀️.rs"]
pub mod capture;
#[path = "🖨️report/🦀️.rs"]
pub mod report;

static NULL: Json = Json::Null;

/// 🔎️ Reads fields of a document without failing: a missing field reads as null, 0 or empty.
pub trait Q {
    fn g(&self, key: &str) -> &Json;
    fn n(&self) -> f64;
    fn on(&self) -> Option<f64>;
    fn s(&self) -> &str;
}

impl Q for Json {
    fn g(&self, key: &str) -> &Json { self.get(key).unwrap_or(&NULL) }
    fn n(&self) -> f64 { self.as_f64().unwrap_or(0.0) }
    fn on(&self) -> Option<f64> { self.as_f64() }
    fn s(&self) -> &str { self.as_str().unwrap_or("") }
}

fn load(source: &str) -> Json { Json::parse(source).expect("authored doctor document") }

/// 🎛️ The authored policy of this checkout.
pub static POLICY: LazyLock<Json> = LazyLock::new(|| load(include_str!("🔣️policy.json")));
/// 📖️ The authored rule catalogue.
pub static RULES: LazyLock<Json> = LazyLock::new(|| load(include_str!("📖️rules/🔣️.json")));
/// 💬️ The authored interface texts.
pub static TEXTS: LazyLock<Json> = LazyLock::new(|| load(include_str!("📖️texts/🔣️.json")));
/// 🧬️ The contract schema.
pub static SCHEMA: LazyLock<Json> = LazyLock::new(|| load(include_str!("🧬️schema/🔣️.json")));
/// 💾️ The storage budget policy: the partitions with their directories and needs.
pub static BUDGET: LazyLock<Json> = LazyLock::new(|| load(include_str!("../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json")));

/// 🩺️ The closed constants of the doctor contract.
pub fn protocol() -> &'static Json { SCHEMA.g("definitions").g("Protocol").g("const") }

/// 🗂️ The areas of the contract in their order.
pub fn areas() -> Vec<&'static str> { protocol().g("areas").as_array().iter().map(|row| row.s()).collect() }

/// 🔢️ `String(number)`.
pub fn num(value: f64) -> String { Json::Float(value).display().unwrap_or_default() }

/// 🧮️ `Math.round`: halves round up.
pub fn round(value: f64) -> f64 { (value + 0.5).floor() }

/// 🧩️ Replaces `{name}` placeholders; a missing value stays visible as the placeholder, an absent value reads `n/a`.
pub fn fill(template: &str, value: &dyn Fn(&str) -> Option<String>) -> String {
    let chars: Vec<char> = template.chars().collect();
    let mut out = String::new();
    let mut at = 0;
    while at < chars.len() {
        if chars[at] == '{' && chars.get(at + 1).is_some_and(|c| c.is_ascii_alphabetic()) {
            let mut end = at + 1;
            while chars.get(end).is_some_and(|c| c.is_ascii_alphanumeric()) { end += 1; }
            if chars.get(end) == Some(&'}') {
                let name: String = chars[at + 1..end].iter().collect();
                match value(&name) { Some(text) => out.push_str(&text), None => out.extend(&chars[at..=end]) }
                at = end + 1;
                continue;
            }
        }
        out.push(chars[at]);
        at += 1;
    }
    out
}

/// 🧩️ Fills a template from the fields of a data object (`null` reads `n/a`).
pub fn fill_data(template: &str, data: &[(String, Json)]) -> String {
    fill(template, &|name| data.iter().find(|(key, _)| key == name).map(|(_, value)| if value.is_null() { "n/a".to_owned() } else { value.display().unwrap_or_default() }))
}

/// 💬️ Renders one interface text in one language.
pub fn text(language: &str, key: &str, values: &[(&str, String)]) -> String {
    let row = TEXTS.g(key);
    assert!(!row.is_null(), "Declared doctor text required: {key}");
    fill(row.g(language).s(), &|name| values.iter().find(|(entry, _)| *entry == name).map(|(_, value)| value.clone()))
}

fn base(word: &str) -> String {
    let name = &word[word.rfind('/').map_or(0, |at| at + 1)..];
    match name.len().checked_sub(4).filter(|at| name.is_char_boundary(*at)) { Some(at) if name[at..].eq_ignore_ascii_case(".exe") => name[..at].to_owned(), _ => name.to_owned() }
}

fn script(word: Option<&&str>) -> bool {
    word.is_some_and(|word| ["script.ts", "script.mjs", "script.js"].iter().any(|ending| word.ends_with(ending)))
}

/// ✂️ Shortens a process command line to what a person needs: launcher, runtime and script path collapse to `repo`, the rest is clipped.
pub fn command_label(raw: &str, limit: usize) -> String {
    let words: Vec<&str> = raw.split_whitespace().collect();
    let launch = |rest: &[&str]| -> String {
        let mut parts = vec!["repo"];
        parts.extend(if rest.first() == Some(&"repo") { &rest[1..] } else { rest });
        parts.join(" ")
    };
    let head = words.first().map(|word| base(word)).unwrap_or_default();
    let mut label = words.join(" ");
    if head == "bun" || head == "node" {
        let mut index = 1;
        while index < words.len() && words[index].starts_with('-') && !script(words.get(index)) { index += if words[index] == "--cwd" { 2 } else { 1 }; }
        let next = words.get(index);
        label = if script(next) || next == Some(&"repo") { launch(words.get(index + 1..).unwrap_or(&[])) } else { std::iter::once(head.as_str()).chain(words.get(index..).unwrap_or(&[]).iter().copied()).collect::<Vec<_>>().join(" ") };
    } else if script(words.first()) {
        label = launch(&words[1..]);
    }
    if label.chars().count() > limit { label.chars().take(limit - 1).collect::<String>() + "…" } else { label }
}

/// ✂️ The command label at the contract bound.
pub fn label(raw: &str) -> String { command_label(raw, protocol().g("maximumCommandCharacters").n() as usize) }

const WRAPPERS: [&str; 16] = ["sh", "bash", "zsh", "dash", "fish", "pwsh", "powershell", "cmd", "env", "nohup", "sudo", "time", "caffeinate", "taskpolicy", "nice", "xargs"];

/// 🔤️ The compiled process patterns of the policy: relevant, excluded and service patterns.
pub struct Patterns { pub relevant: Vec<PatternMatcher>, pub excluded: Vec<PatternMatcher>, pub services: Vec<PatternMatcher> }

fn compile(rows: &Json) -> Vec<PatternMatcher> { rows.as_array().iter().map(|row| PatternMatcher::compile(row.s()).expect("authored process pattern")).collect() }

/// 🔤️ The process patterns of the policy.
pub static PATTERNS: LazyLock<Patterns> = LazyLock::new(|| { let rows = POLICY.g("processes"); Patterns { relevant: compile(rows.g("patterns")), excluded: compile(rows.g("exclude")), services: compile(rows.g("services")) } });

/// 🎯️ Decides whether a process belongs to the repo tool chain: its program and first arguments match a declared pattern and no exclusion; shells and wrappers never do.
pub fn command_relevant(command: &str) -> bool {
    let words: Vec<&str> = command.split_whitespace().collect();
    let program = words.first().map(|word| base(word)).unwrap_or_default();
    if WRAPPERS.contains(&program.as_str()) || program == "tee" || program == "script" { return false; }
    let head = words.iter().take(8).copied().collect::<Vec<_>>().join(" ");
    PATTERNS.relevant.iter().any(|pattern| pattern.is_match(&head)) && !PATTERNS.excluded.iter().any(|pattern| pattern.is_match(&head))
}

fn run_of(chars: &[char], from: usize, member: impl Fn(char) -> bool) -> usize { chars[from..].iter().take_while(|c| member(**c)).count() }

fn secret_option(run: &str) -> bool {
    let lower = run.to_ascii_lowercase();
    ["token", "secret", "password", "passwd", "apikey", "api-key", "authorization", "credential"].iter().any(|word| lower.contains(word))
}

fn secret_assignment(run: &str) -> bool { ["TOKEN", "SECRET", "PASSWORD", "PASSWD", "APIKEY", "API_KEY", "CREDENTIAL"].iter().any(|word| run.contains(word)) }

/// 🙈️ Hides the values of secret-looking options and assignments in a command line before it enters a report that people paste into tickets.
pub fn redact_command(command: &str) -> String {
    let chars: Vec<char> = command.chars().collect();
    let mut out = String::new();
    let mut at = 0;
    while at < chars.len() {
        if chars[at] == '-' {
            let dashes = run_of(&chars, at, |c| c == '-').min(2);
            let name = run_of(&chars, at + dashes, |c| c.is_ascii_alphabetic() || c == '-');
            let end = at + dashes + name;
            let run: String = chars[at + dashes..end].iter().collect();
            if secret_option(&run) {
                let (separator, value_at) = if chars.get(end) == Some(&'=') { (true, end + 1) } else { (false, end + run_of(&chars, end, char::is_whitespace)) };
                if (separator || value_at > end) && chars.get(value_at).is_some_and(|c| !c.is_whitespace()) {
                    out.extend(&chars[at..end]);
                    out.push_str("=***");
                    at = value_at + run_of(&chars, value_at, |c| !c.is_whitespace());
                    continue;
                }
            }
        }
        out.push(chars[at]);
        at += 1;
    }
    let chars: Vec<char> = out.chars().collect();
    let (mut out, mut at) = (String::new(), 0);
    let word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    while at < chars.len() {
        if word(chars[at]) && (at == 0 || !word(chars[at - 1])) {
            let end = at + run_of(&chars, at, word);
            let run: String = chars[at..end].iter().collect();
            if secret_assignment(&run) && chars.get(end) == Some(&'=') && chars.get(end + 1).is_some_and(|c| !c.is_whitespace()) {
                out.push_str(&run);
                out.push_str("=***");
                at = end + 1 + run_of(&chars, end + 1, |c| !c.is_whitespace());
                continue;
            }
            out.push_str(&run);
            at = end;
            continue;
        }
        out.push(chars[at]);
        at += 1;
    }
    let chars: Vec<char> = out.chars().collect();
    let (mut out, mut at) = (String::new(), 0);
    while at < chars.len() {
        let mut done = false;
        if word(chars[at]) && (at == 0 || !word(chars[at - 1])) {
            for keyword in ["Bearer", "Basic"] {
                let length = keyword.len();
                if chars[at..].iter().take(length).collect::<String>() != keyword { continue; }
                let spaces = run_of(&chars, at + length, char::is_whitespace);
                let secret = run_of(&chars, at + length + spaces, |c| c.is_ascii_alphanumeric() || "._~+/=-".contains(c));
                if spaces > 0 && secret >= 8 {
                    out.push_str(keyword);
                    out.push_str(" ***");
                    at += length + spaces + secret;
                    done = true;
                    break;
                }
            }
        }
        if !done { out.push(chars[at]); at += 1; }
    }
    out
}

/// 📏️ Keeps the tail of a long resource name, which is the part that tells resources apart.
pub fn clip_resource(text: &str, limit: usize) -> String {
    let count = text.chars().count();
    if count > limit { format!("…{}", text.chars().skip(count - limit + 1).collect::<String>()) } else { text.to_owned() }
}

/// 📏️ The resource clip of the report.
pub fn clip(text: &str) -> String { clip_resource(text, 80) }

/// 🧾️ Checks the authored documents the way the TypeScript readers do: ordered thresholds, repairs that point back at their rules, texts that agree between languages and use declared data only.
pub fn check_catalogue() -> Result<(), String> {
    let policy = &*POLICY;
    let pairs = [("leases.wait", policy.g("leases").g("waitWarnSeconds"), policy.g("leases").g("waitErrorSeconds")), ("leases.hold", policy.g("leases").g("holdWarnSeconds"), policy.g("leases").g("holdErrorSeconds")), ("capacity.wait", policy.g("capacity").g("waitWarnSeconds"), policy.g("capacity").g("waitErrorSeconds")), ("host.load", policy.g("host").g("loadPerCoreWarn"), policy.g("host").g("loadPerCoreError")), ("host.images", policy.g("host").g("imagesWarn"), policy.g("host").g("imagesError")), ("storage.free", policy.g("storage").g("freePercentError"), policy.g("storage").g("freePercentWarn")), ("storage.host", policy.g("storage").g("hostFreeErrorBytes"), policy.g("storage").g("hostFreeWarnBytes"))];
    for (name, low, high) in pairs { if low.n() >= high.n() { return Err(format!("thresholds must rise: {name}")); } }
    let placeholders = |text: &str| -> Vec<String> { let names = std::cell::RefCell::new(Vec::<String>::new()); fill(text, &|name| { if !names.borrow().contains(&name.to_owned()) { names.borrow_mut().push(name.to_owned()); } None }); let mut names = names.into_inner(); names.sort(); names };
    for (id, rule) in RULES.entries() {
        let area = rule.g("area").s();
        if !id.starts_with(&format!("{area}.")) { return Err(format!("rule id must start with its area: {id}")); }
        let data: Vec<&str> = rule.g("data").as_array().iter().map(|row| row.s()).collect();
        for key in ["title", "detail"] {
            if placeholders(rule.g(key).g("en").s()) != placeholders(rule.g(key).g("de").s()) { return Err(format!("texts differ in placeholders: {id} {key}")); }
            for language in ["en", "de"] { for name in placeholders(rule.g(key).g(language).s()) { if !data.contains(&name.as_str()) { return Err(format!("undeclared data {name}: {id}")); } } }
        }
        let fix = rule.g("fix");
        for name in placeholders(fix.g("command").s()) { if !data.contains(&name.as_str()) { return Err(format!("command uses undeclared data {name}: {id}")); } }
        if fix.g("kind").s() == "automatic" {
            let repair = policy.g("repairs").as_array().iter().find(|row| row.g("id").s() == fix.g("repair").s());
            if !repair.is_some_and(|row| row.g("rules").as_array().iter().any(|name| name.s() == id)) { return Err(format!("automatic fix must be a declared repair: {id}")); }
        } else if !fix.g("repair").is_null() { return Err(format!("only automatic fixes name a repair: {id}")); }
        if fix.g("kind").s() == "command" && fix.g("command").is_null() { return Err(format!("command fixes need a command: {id}")); }
    }
    for repair in policy.g("repairs").as_array() {
        for rule in repair.g("rules").as_array() {
            let row = RULES.g(rule.s());
            if row.g("fix").g("kind").s() != "automatic" || row.g("fix").g("repair").s() != repair.g("id").s() || row.g("area").s() != repair.g("area").s() { return Err(format!("repair names a rule that does not point back: {}", repair.g("id").s())); }
        }
    }
    Ok(())
}
