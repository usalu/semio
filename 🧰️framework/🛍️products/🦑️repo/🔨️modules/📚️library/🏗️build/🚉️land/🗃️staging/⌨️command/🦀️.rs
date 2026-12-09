//! 🗃️ The public `repo land checkout|delete` routes before script runtime selection: they stage live files into `<stage>/tree` and remember their base hashes in `<stage>/stage.json`.
//! @see ../../🧬️schema/🔣️.json the `Stage` document this route writes

use semio_framework_repo_cli_launcher_context as version;
use semio_framework_hash::sha256_hex;
use serde::{de::{MapAccess, Visitor}, Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;
use std::{fmt, fs, io::{self, Write}, path::{Component, Path, PathBuf}, sync::LazyLock};

static POLICY: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../🔣️.json")).expect("landing policy"));
static TEXTS: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../📖️texts/🔣️.json")).expect("landing messages"));

const VALUED: [&str; 3] = ["--lane", "--title", "--wave"];
const PLAIN: [&str; 7] = ["--json", "--dry-run", "--outage", "--rebase", "--no-wait", "--bench", "--list"];

#[derive(Clone)]
struct Refusal { key: &'static str, values: Vec<(&'static str, String)> }

fn refuse(key: &'static str, values: Vec<(&'static str, String)>) -> Refusal { Refusal { key, values } }

fn text(language: &str, key: &str, values: &[(&str, String)]) -> String {
    let mut line = TEXTS["messages"][key][language].as_str().expect("landing message").to_owned();
    for (name, value) in values { line = line.replace(&format!("{{{name}}}"), value); }
    line
}

struct Options { words: Vec<String>, json: bool, lane: Option<String>, title: Option<String>, language: Option<String>, error: Option<Refusal> }

fn options(args: &[String]) -> Options {
    let mut found = Options { words: Vec::new(), json: false, lane: None, title: None, language: None, error: None };
    let mut tail = false;
    let mut args = args.iter();
    while let Some(argument) = args.next() {
        if tail || !argument.starts_with('-') || argument == "-" { found.words.push(argument.clone()); continue; }
        if argument == "--" { tail = true; continue; }
        let (name, inline) = argument.split_once('=').map_or((argument.as_str(), None), |(name, value)| (name, Some(value.to_owned())));
        if VALUED.contains(&name) || matches!(name, "--language" | "--tool" | "--workers" | "--graph-policy") {
            let value = inline.or_else(|| args.next().cloned()).filter(|value| !value.is_empty() && !value.starts_with("--"));
            match (name, value) {
                (_, None) => { found.error.get_or_insert_with(|| refuse("option.value", vec![("option", name.to_owned())])); }
                ("--lane", Some(value)) => found.lane = Some(value),
                ("--title", Some(value)) => found.title = Some(value),
                ("--language", Some(value)) if matches!(value.as_str(), "en" | "de") => found.language = Some(value),
                ("--language", Some(value)) => { found.error.get_or_insert_with(|| refuse("language.unknown", vec![("value", value)])); }
                _ => (),
            }
        } else if PLAIN.contains(&name) && inline.is_none() {
            found.json |= name == "--json";
        } else { found.error.get_or_insert_with(|| refuse("option.unknown", vec![("option", argument.clone())])); }
    }
    found
}

fn lexical(path: &Path) -> PathBuf {
    let mut parts: Vec<Component<'_>> = Vec::new();
    for part in path.components() {
        match part {
            Component::CurDir => (),
            Component::ParentDir if matches!(parts.last(), Some(Component::Normal(_))) => { parts.pop(); }
            Component::ParentDir if matches!(parts.last(), Some(Component::RootDir | Component::Prefix(_))) => (),
            other => parts.push(other),
        }
    }
    parts.iter().collect()
}

fn resolve(base: &Path, input: &Path) -> PathBuf { lexical(&base.join(input)) }

/// 📍️ Resolves one path to a checkout-relative POSIX path of a regular-file candidate; protected folders, paths outside the checkout and overlong paths are refused.
fn checkout_path(root: &Path, cwd: &Path, input: &str) -> Result<String, Refusal> {
    let base = lexical(root);
    let local = resolve(cwd, Path::new(input));
    let candidate = if Path::new(input).is_absolute() { lexical(Path::new(input)) }
        else if local.exists() && local.strip_prefix(&base).is_ok() { local } else { resolve(&base, Path::new(input)) };
    let outside = || refuse("path.outside", vec![("path", input.to_owned())]);
    let inside = candidate.strip_prefix(&base).map_err(|_| outside())?;
    let segments: Vec<&str> = inside.components().map(|part| part.as_os_str().to_str().unwrap_or("")).collect();
    if segments.is_empty() { return Err(outside()); }
    let name = segments.join("/");
    let limits = &POLICY["limits"];
    if name.encode_utf16().count() as u64 > limits["maximumPathCharacters"].as_u64().expect("landing path limit") {
        return Err(refuse("path.long", vec![("path", input.to_owned())]));
    }
    if segments.iter().any(|segment| POLICY["refusedSegments"].as_array().is_some_and(|rows| rows.iter().any(|row| row == segment))) {
        return Err(refuse("path.segment", vec![("path", input.to_owned())]));
    }
    Ok(name)
}

#[derive(Default)]
struct Bases(Vec<(String, Option<String>)>);

impl<'de> Deserialize<'de> for Bases {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Rows;
        impl<'de> Visitor<'de> for Rows {
            type Value = Bases;
            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result { formatter.write_str("a map of base hashes") }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Bases, A::Error> {
                let mut rows = Vec::new();
                while let Some(row) = map.next_entry::<String, Option<String>>()? { rows.push(row); }
                Ok(Bases(rows))
            }
        }
        deserializer.deserialize_map(Rows)
    }
}

impl Serialize for Bases {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut map = serializer.serialize_map(Some(self.0.len()))?;
        for (path, base) in &self.0 { map.serialize_entry(path, base)?; }
        map.end()
    }
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Stage {
    version: u8,
    id: String,
    lane: String,
    title: String,
    bases: Bases,
    deletes: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    after: Option<Vec<String>>,
}

fn identifier(value: &str) -> bool {
    value.len() <= 64 && value.bytes().next().is_some_and(|byte| byte.is_ascii_alphanumeric())
        && value.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
}

fn digest(value: &str) -> bool { value.len() == 64 && value.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')) }

fn read_stage(directory: &Path) -> Result<Option<Stage>, Refusal> {
    let file = directory.join("stage.json");
    if !file.exists() { return Ok(None); }
    let invalid = |details: String| refuse("stage.invalid", vec![("directory", directory.to_string_lossy().into_owned()), ("details", details.chars().take(400).collect())]);
    let bytes = fs::read(&file).map_err(|error| invalid(error.to_string()))?;
    let stage: Stage = serde_json::from_slice(&bytes).map_err(|error| invalid(error.to_string()))?;
    let valid = stage.version == 1 && identifier(&stage.id) && (1..=64).contains(&stage.lane.chars().count()) && stage.title.chars().count() <= 200
        && stage.bases.0.iter().all(|(_, base)| base.as_deref().is_none_or(digest))
        && stage.after.as_ref().is_none_or(|ids| ids.iter().all(|id| identifier(id)));
    if valid { Ok(Some(stage)) } else { Err(invalid("the document does not match the Stage schema".into())) }
}

fn fresh(directory: &Path, lane: &str, title: &str) -> Stage {
    let name = directory.file_name().and_then(|name| name.to_str()).unwrap_or_default();
    let mut id = String::new();
    let mut separated = true;
    for character in name.chars() {
        if character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-') { id.push(character); separated = false; }
        else if !separated { id.push('-'); separated = true; }
    }
    let id: String = id.trim_start_matches(|character: char| !character.is_ascii_alphanumeric()).chars().take(64).collect();
    Stage { version: 1, id: if id.is_empty() { "stage".into() } else { id }, lane: lane.into(), title: title.into(), bases: Bases::default(), deletes: Vec::new(), after: None }
}

fn write_atomic(path: &Path, data: &[u8]) -> io::Result<()> {
    fs::create_dir_all(path.parent().unwrap_or(Path::new(".")))?;
    let temporary = PathBuf::from(format!("{}.{}.tmp", path.display(), std::process::id()));
    let mut file = fs::File::create(&temporary)?;
    file.write_all(data)?;
    file.sync_all()?;
    drop(file);
    fs::rename(&temporary, path)
}

fn write_stage(directory: &Path, stage: &Stage) -> io::Result<()> {
    let mut bytes = Vec::new();
    let mut serializer = serde_json::Serializer::with_formatter(&mut bytes, serde_json::ser::PrettyFormatter::with_indent(b" "));
    stage.serialize(&mut serializer).map_err(io::Error::other)?;
    write_atomic(&directory.join("stage.json"), &bytes)
}

fn base_of(bases: &Bases, path: &str) -> bool { bases.0.iter().any(|(name, _)| name == path) }

fn failed(error: io::Error) -> Refusal { refuse("stage.invalid", vec![("directory", String::new()), ("details", error.to_string())]) }

fn checkout(root: &Path, directory: &Path, paths: &[String], lane: &str, title: &str, cwd: &Path) -> Result<Vec<(String, bool)>, Refusal> {
    let mut stage = read_stage(directory)?.unwrap_or_else(|| fresh(directory, lane, title));
    let mut rows = Vec::new();
    let mut named = Vec::new();
    for input in paths {
        let path = checkout_path(root, cwd, input)?;
        let live = root.join(&path);
        if live.exists() && !live.is_file() { return Err(refuse("path.kind", vec![("path", input.clone())])); }
        if live.exists() {
            let bytes = fs::read(&live).map_err(failed)?;
            let sha = sha256_hex(&bytes);
            if !base_of(&stage.bases, &path) { stage.bases.0.push((path.clone(), Some(sha.clone()))); }
            if !directory.join("tree").join(&path).exists() { write_atomic(&directory.join("tree").join(&path), &bytes).map_err(failed)?; }
            if !directory.join("base").join(&sha).exists() { write_atomic(&directory.join("base").join(&sha), &bytes).map_err(failed)?; }
            rows.push((path.clone(), false));
        } else {
            if !base_of(&stage.bases, &path) { stage.bases.0.push((path.clone(), None)); }
            rows.push((path.clone(), true));
        }
        named.push(path);
    }
    if !lane.is_empty() { stage.lane = lane.into(); }
    if !title.is_empty() { stage.title = title.into(); }
    stage.deletes.retain(|path| !named.contains(path));
    write_stage(directory, &stage).map_err(failed)?;
    Ok(rows)
}

fn delete(root: &Path, directory: &Path, paths: &[String], cwd: &Path) -> Result<(), Refusal> {
    let mut stage = read_stage(directory)?.unwrap_or_else(|| fresh(directory, "agent", ""));
    for input in paths {
        let path = checkout_path(root, cwd, input)?;
        let live = root.join(&path);
        let bytes = if live.is_file() { fs::read(&live).ok() } else { None };
        let Some(bytes) = bytes else { return Err(refuse("base.gone", vec![("path", path)])); };
        let sha = sha256_hex(&bytes);
        if !base_of(&stage.bases, &path) { stage.bases.0.push((path.clone(), Some(sha.clone()))); }
        if !directory.join("base").join(&sha).exists() { write_atomic(&directory.join("base").join(&sha), &bytes).map_err(failed)?; }
        let _ = fs::remove_file(directory.join("tree").join(&path));
        if !stage.deletes.contains(&path) { stage.deletes.push(path); }
    }
    stage.deletes.sort();
    write_stage(directory, &stage).map_err(failed)
}

#[derive(Serialize)]
struct Receipt<'a> { version: u8, directory: &'a str, paths: &'a [String] }

fn selected(words: &[String]) -> Option<(&'static str, &[String])> {
    let words = words.strip_prefix(&["build".to_owned()]).unwrap_or(words);
    match words {
        [land, keyword, rest @ ..] if land == "land" && keyword == "checkout" => Some(("checkout", rest)),
        [land, keyword, rest @ ..] if land == "land" && keyword == "delete" => Some(("delete", rest)),
        _ => None,
    }
}

/// 🚪️ Stages or unstages live files through the native repository entry point; every refusal is rendered in the resolved language with exit status 2.
pub fn try_run(args: &[String]) -> Option<i32> {
    let parsed = options(args);
    let (keyword, rest) = selected(&parsed.words)?;
    let env = |name: &str| std::env::var(name).ok();
    let prepared = (|| {
        let start = version::start_directory(&env).map_err(|error| error.to_string())?;
        let root = version::required_root(&start)?.to_path_buf();
        let registry = version::registry(&root)?;
        let protocol = version::language_protocol(&root, &registry)?;
        let offered = registry["languages"].as_array().expect("launcher languages");
        let locale = version::language(&protocol, offered, args, &env, version::system_languages)?.to_owned();
        Ok::<_, String>((root, locale))
    })();
    let (root, locale) = match prepared { Ok(value) => value, Err(error) => { eprintln!("{error}"); return Some(2); } };
    let shown = parsed.language.clone().unwrap_or(locale);
    let outcome = match &parsed.error { Some(error) => Err(refuse(error.key, error.values.clone())), None => run(&root, &parsed, keyword, rest, &shown, &env) };
    Some(match outcome {
        Ok(lines) => { let _ = writeln!(io::stdout().lock(), "{lines}"); 0 }
        Err(refusal) => { eprintln!("{}", text(&shown, refusal.key, &refusal.values)); 2 }
    })
}

fn run(root: &Path, parsed: &Options, keyword: &str, rest: &[String], language: &str, env: &dyn Fn(&str) -> Option<String>) -> Result<String, Refusal> {
    let cwd = std::env::current_dir().map_err(failed)?;
    let (directory_word, paths) = match rest.split_first() { Some((first, paths)) if !paths.is_empty() => (first, paths), _ => return Err(refuse("usage", Vec::new())) };
    let directory = resolve(&cwd, Path::new(directory_word));
    let shown = directory.to_string_lossy().into_owned();
    let mut lines = Vec::new();
    if keyword == "checkout" {
        let lane = parsed.lane.clone().or_else(|| env("SEMIO_LAND_LANE")).unwrap_or_else(|| "agent".into());
        for (path, new) in checkout(root, &directory, paths, &lane, parsed.title.as_deref().unwrap_or(""), &cwd)? {
            lines.push(text(language, if new { "checkout.new" } else { "checkout.existing" }, &[("path", path)]));
        }
    } else {
        delete(root, &directory, paths, &cwd)?;
        lines.extend(paths.iter().map(|path| text(language, "checkout.deleted", &[("path", path.clone())])));
    }
    lines.push(text(language, "checkout.done", &[("count", paths.len().to_string()), ("directory", shown.clone())]));
    if parsed.json { return serde_json::to_string_pretty(&Receipt { version: 1, directory: &shown, paths }).map_err(|error| failed(error.into())); }
    Ok(lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree(base: &Path, prefix: &str, found: &mut serde_json::Map<String, Value>) {
        let Ok(entries) = fs::read_dir(base) else { return };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let path = if prefix.is_empty() { name } else { format!("{prefix}/{name}") };
            if entry.path().is_dir() { tree(&entry.path(), &path, found); } else { found.insert(path, fs::read_to_string(entry.path()).unwrap().into()); }
        }
    }

    fn snapshot(base: &Path) -> Value {
        let mut found = serde_json::Map::new();
        tree(base, "", &mut found);
        Value::Object(found)
    }

    #[test]
    fn staging_matches_the_typescript_oracle_vectors() {
        let scenarios: Value = serde_json::from_str(include_str!("../🧪️tests/cases.json")).unwrap();
        for (index, scenario) in scenarios.as_array().unwrap().iter().enumerate() {
            let root = std::env::temp_dir().join(format!("land-staging-{}-{index}", std::process::id()));
            let _ = fs::remove_dir_all(&root);
            for (path, content) in scenario["files"].as_object().unwrap() {
                fs::create_dir_all(root.join(path).parent().unwrap()).unwrap();
                fs::write(root.join(path), content.as_str().unwrap()).unwrap();
            }
            let stage = root.join("stage-dir");
            for step in scenario["steps"].as_array().unwrap() {
                let paths: Vec<String> = step["paths"].as_array().unwrap().iter().map(|path| path.as_str().unwrap().to_owned()).collect();
                let outcome = if step["op"] == "checkout" {
                    checkout(&root, &stage, &paths, step["lane"].as_str().unwrap(), step["title"].as_str().unwrap(), &root)
                        .map(|rows| ["en", "de"].map(|language| rows.iter().map(|(path, new)| text(language, if *new { "checkout.new" } else { "checkout.existing" }, &[("path", path.clone())])).collect::<Vec<_>>()))
                } else {
                    delete(&root, &stage, &paths, &root).map(|()| ["en", "de"].map(|language| paths.iter().map(|path| text(language, "checkout.deleted", &[("path", path.clone())])).collect::<Vec<_>>()))
                };
                match outcome {
                    Ok(lines) => {
                        assert_eq!(step["result"], "ok", "{}", scenario["name"]);
                        assert_eq!(serde_json::json!(lines[0]), step["lines"]["en"], "{}", scenario["name"]);
                        assert_eq!(serde_json::json!(lines[1]), step["lines"]["de"], "{}", scenario["name"]);
                    }
                    Err(refusal) => {
                        assert_eq!(step["result"], "refused", "{}", scenario["name"]);
                        assert_eq!(format!("land.{}", refusal.key), step["key"].as_str().unwrap());
                        let values: serde_json::Map<String, Value> = refusal.values.iter().map(|(name, value)| ((*name).to_owned(), value.clone().into())).collect();
                        assert_eq!(Value::Object(values), step["values"]);
                        for language in ["en", "de"] { assert_eq!(text(language, refusal.key, &refusal.values), step["messages"][language].as_str().unwrap()); }
                    }
                }
                let staged = fs::read_to_string(stage.join("stage.json")).ok();
                assert_eq!(staged.as_deref(), step["stage"].as_str(), "{} {}", scenario["name"], step["op"]);
                assert_eq!(snapshot(&stage.join("tree")), step["tree"], "{}", scenario["name"]);
                assert_eq!(snapshot(&stage.join("base")), step["base"], "{}", scenario["name"]);
            }
            let _ = fs::remove_dir_all(&root);
        }
    }

    #[test]
    fn options_and_routes_follow_the_land_grammar() {
        let words = |args: &[&str]| {
            let args: Vec<String> = args.iter().map(|word| (*word).to_owned()).collect();
            let parsed = options(&args);
            (selected(&parsed.words).map(|(keyword, rest)| (keyword, rest.len())), parsed.error.map(|error| error.key), parsed.json)
        };
        assert_eq!(words(&["land", "checkout", "stage", "a.ts"]), (Some(("checkout", 2)), None, false));
        assert_eq!(words(&["build", "--tool", "semio", "land", "delete", "stage", "a.ts", "--json"]), (Some(("delete", 2)), None, true));
        assert_eq!(words(&["land", "status"]).0, None);
        assert_eq!(words(&["land", "check", "stage"]).0, None);
        assert_eq!(words(&["land", "checkout", "stage", "a.ts", "--nope"]).1, Some("option.unknown"));
        assert_eq!(words(&["land", "checkout", "stage", "a.ts", "--lane"]).1, Some("option.value"));
        assert_eq!(words(&["land", "checkout", "stage", "a.ts", "--language", "fr"]).1, Some("language.unknown"));
    }
}
