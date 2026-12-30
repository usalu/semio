"""🧾️ Writes `receipts.json`: the model conversion of one crate from finished sentences to typed faults."""
import json, pathlib, re

here = pathlib.Path(__file__).resolve().parent
HOME = pathlib.Path.cwd() / "🧰️framework/🛍️products/🦑️repo/🔨️modules"
BASE = "📚️library/🏃️process/🦀️cargo/🛤️native/🧾️receipts"
SESSION = "📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🦀️.rs"
REQUEST = "📚️library/🏗️build/⌨️command/🦀️cargo/📥️request/🦀️.rs"

source = (HOME / BASE / "🦀️.rs").read_text(encoding="utf8")
lines = source.split("\n")
new = source


def swap(old, replacement, count=1):
    global new
    assert new.count(old) == count, (old, new.count(old))
    new = new.replace(old, replacement)


TABLE = [
    ("not-json", "failed", "The Cargo provenance receipt is not valid JSON.", "Der Cargo-Herkunftsbeleg ist kein gültiges JSON."),
    ("unknown-schema", "failed", "The Cargo provenance receipt has an unknown schema.", "Der Cargo-Herkunftsbeleg hat ein unbekanntes Schema."),
    ("not-object", "failed", "Cargo provenance receipt: {name} must be an object.", "Cargo-Herkunftsbeleg: {name} muss ein Objekt sein."),
    ("not-array", "failed", "Cargo provenance receipt: {name} must be an array.", "Cargo-Herkunftsbeleg: {name} muss eine Liste sein."),
    ("not-string", "failed", "Cargo provenance receipt: {name} must be a string.", "Cargo-Herkunftsbeleg: {name} muss eine Zeichenkette sein."),
    ("not-number", "failed", "Cargo provenance receipt: {name} must be a finite number.", "Cargo-Herkunftsbeleg: {name} muss eine endliche Zahl sein."),
    ("not-boolean", "failed", "Cargo provenance receipt: {name} must be true or false.", "Cargo-Herkunftsbeleg: {name} muss wahr oder falsch sein."),
    ("not-digest", "failed", "Cargo provenance receipt: {name} must be a SHA-256 digest.", "Cargo-Herkunftsbeleg: {name} muss ein SHA-256-Hashwert sein."),
    ("unknown-field", "failed", "Cargo provenance receipt: {name} carries the unknown field {field}.", "Cargo-Herkunftsbeleg: {name} enthält das unbekannte Feld {field}."),
    ("unknown-reference", "failed", "Cargo provenance receipt: {name} names no recorded entry.", "Cargo-Herkunftsbeleg: {name} verweist auf keinen erfassten Eintrag."),
    ("input-row", "failed", "Cargo provenance receipt: an input row lost its path, kind or digest.", "Cargo-Herkunftsbeleg: einer Eingabezeile fehlt Pfad, Art oder Hashwert."),
    ("checksum-row", "failed", "Cargo provenance receipt: a dep-info checksum lost its path, digest or length.", "Cargo-Herkunftsbeleg: einer Dep-Info-Prüfsumme fehlt Pfad, Hashwert oder Länge."),
    ("too-large", "refused", "The Cargo provenance receipt exceeds its limit of {limit} bytes.", "Der Cargo-Herkunftsbeleg überschreitet seine Grenze von {limit} Bytes."),
    ("io", "failed", "Cannot read or write the Cargo receipt at {path}. Detail: {detail}", "Der Cargo-Beleg unter {path} lässt sich nicht lesen oder schreiben. Detail: {detail}"),
    ("unmatched", "failed", "The child build gave no matching successful Cargo receipt.", "Der Unterbau lieferte keinen passenden erfolgreichen Cargo-Beleg."),
    ("not-a-directory", "refused", "The Cargo receipt directory {path} is not a real directory.", "Das Cargo-Belegverzeichnis {path} ist kein echtes Verzeichnis."),
    ("not-bounded", "refused", "The Cargo receipt file {path} is not a regular file within its size limit.", "Die Cargo-Belegdatei {path} ist keine normale Datei innerhalb der Größengrenze."),
]


def fault(code, **values):
    return f'Fault::new("cargo.receipt.{code}")' + "".join(f'.with("{name}", {value})' for name, value in values.items())


def internal(code, detail):
    return f'Fault::internal("cargo.receipt.{code}", "{detail}")'


swap("use semio_framework_hash::sha256_hex;\n", "use semio_framework_hash::sha256_hex;\nuse semio_framework_repo_outcome::{Fault, Outcome, Phrase};\n")
start = new.index("/// 🗣️ A receipt message")
end = new.index("/// 🔗 The sources a dep-info")
new = new[:start] + '''/// 🗣️ A receipt message of the schema in one language.
pub fn sentence(language: &str, name: &str, values: &[(&str, String)]) -> String {
    values.iter().fold(constant("Messages")[language][name].as_str().unwrap_or(name).to_owned(), |text, (key, value)| text.replace(&format!("{{{key}}}"), value))
}

/// 📇️ The table row of a receipt fault.
pub fn phrase(code: &str) -> Option<Phrase<'static>> {
    let row = &constant("Faults")[code];
    Some(Phrase { outcome: Outcome::of_key(row["outcome"].as_str()?)?, en: row["en"].as_str()?, de: row["de"].as_str()? })
}

fn io(path: &Path, error: impl std::fmt::Display) -> Fault { Fault::new("cargo.receipt.io").with("path", path.display()).with("detail", error) }

''' + new[end:]

swap('return Err("Cargo provenance receipt observed one input twice with different digests".into());', f'return Err({internal("input-twice", "one input was observed twice with different digests")});')
swap('return Err(format!("Cargo provenance receipt witness field {} must be a string or null", key.unwrap_or(""))),', 'return Err(Fault::internal("cargo.receipt.witness-field", format!("witness field {} is neither a string nor null", key.unwrap_or("")))),')
swap('_ => Err("Cargo provenance receipt compiler resource names no single recorded unit".into())', f'_ => Err({internal("resource-unit", "a compiler resource names no single recorded unit")})')
swap('fn refuse<T>(detail: &str) -> Result<T, String> { Err(format!("Cargo provenance receipt {detail}")) }', 'fn refuse<T>(code: &\'static str) -> Result<T, Fault> { Err(Fault::new(code)) }\n\nfn named<T>(code: &\'static str, name: &str) -> Result<T, Fault> { Err(Fault::new(code).with("name", name)) }')
swap('return refuse(&format!("{name} must be an object")); }', 'return named("cargo.receipt.not-object", name); }')
swap('Some((key, _)) => refuse(&format!("{name} carries the unknown field {key}")), None => Ok(value)', f'Some((key, _)) => Err({fault("unknown-field", name="name", field="key")}), None => Ok(value)')
for code, old in (("not-array", '_ => refuse(&format!("{name} must be an array"))'), ("not-string", '_ => refuse(&format!("{name} must be a string"))'), ("not-number", '_ => refuse(&format!("{name} must be a finite number"))'), ("not-digest", '_ => refuse(&format!("{name} must be a sha256 digest"))')):
    swap(old, f'_ => named("cargo.receipt.{code}", name)')
swap("fn count(value: Option<&Json>, limit: usize, message: &str)", "fn count(value: Option<&Json>, limit: usize, name: &str)")
swap("Ok(at as usize), _ => refuse(message) }", 'Ok(at as usize), _ => named("cargo.receipt.unknown-reference", name) }')
swap('&format!("witness {} names no interned string", key.unwrap_or(""))', 'key.unwrap_or("witness")')
swap('refuse("is not valid JSON")', 'refuse("cargo.receipt.not-json")')
swap('refuse("has an unknown schema")', 'refuse("cargo.receipt.unknown-schema")')
swap('count(value, strings.len(), &format!("{name} names no interned string"))', "count(value, strings.len(), name)")
swap('refuse("input row lost its path, kind or digest")', 'refuse("cargo.receipt.input-row")', 2)
swap('"resource names no interned witness"', '"resource witness"')
swap('refuse("witness input must be an object")', 'named("cargo.receipt.not-object", "witness input")')
swap('refuse("dep-info checksum lost its path, digest or length")', 'refuse("cargo.receipt.checksum-row")')
swap('"unit names no interned input"', '"unit input"')
swap('.ok_or("Cargo provenance receipt unit message must be an object")?', '.ok_or_else(|| Fault::new("cargo.receipt.not-object").with("name", "unit message"))?')
swap('"compiler resource names no recorded unit"', '"compiler resource unit"')
swap('_ => return refuse("cancelled must be a boolean") };', '_ => return named("cargo.receipt.not-boolean", "cancelled") };')
swap('return Err("Provenance leaves must be SHA-256 hex digests".into()); }', f'return Err({internal("leaf", "provenance leaves must be SHA-256 hex digests")}); }}')
swap('return Err("Cargo provenance receipt exceeds its byte limit".into()); }', f'return Err({fault("too-large", limit="limit()")}); }}')
swap("semio_framework_repo_cargo_capture::publish(path, text.as_bytes())?;", "semio_framework_repo_cargo_capture::publish(path, text.as_bytes()).map_err(|detail| io(path, detail))?;")
swap('.ok_or("Closed Cargo receipt request required")?;', f'.ok_or_else(|| {internal("request", "a closed Cargo receipt request is required")})?;')
swap('_ => Err("Closed Cargo receipt request required".into()) }', f'_ => Err({internal("request", "a closed Cargo receipt request is required")}) }}')
swap('let refused = || "Matching successful Cargo receipt required".to_owned();', 'let refused = || Fault::new("cargo.receipt.unmatched");')
swap('return Err("Absolute Cargo receipt directory required".into()); }', f'return Err({internal("relative-directory", "the Cargo receipt directory must be absolute")}); }}')
swap("symlink_metadata(&root).map_err(|error| error.to_string())?;", "symlink_metadata(&root).map_err(|error| io(&root, error))?;")
swap('return Err("Physical Cargo receipt directory required".into()); }', f'return Err({fault("not-a-directory", path="root.display()")}); }}')
swap("symlink_metadata(receipt_path).map_err(|error| error.to_string())?;", "symlink_metadata(receipt_path).map_err(|error| io(receipt_path, error))?;")
swap('return Err("Bounded physical Cargo receipt required".into()); }', f'return Err({fault("not-bounded", path="receipt_path.display()")}); }}')
swap('read_to_string(receipt_path).map_err(|error| error.to_string())?).filter(|value| matches!(value, Json::Obj(_))).ok_or("Cargo receipt object required")?;', 'read_to_string(receipt_path).map_err(|error| io(receipt_path, error))?).filter(|value| matches!(value, Json::Obj(_))).ok_or_else(|| Fault::new("cargo.receipt.not-object").with("name", "receipt"))?;')
swap("open(output(directory, request)?).map_err(|error| error.to_string())?;\n    #[cfg(unix)]\n    std::os::unix::fs::PermissionsExt::set_mode(&mut file.metadata().map_err(|error| error.to_string())?.permissions(), 0o600);\n    std::io::Write::write_all(&mut file, reply.compact().as_bytes()).map_err(|error| error.to_string())",
     "open(output(directory, request)?).map_err(|error| io(Path::new(directory), error))?;\n    #[cfg(unix)]\n    std::os::unix::fs::PermissionsExt::set_mode(&mut file.metadata().map_err(|error| io(Path::new(directory), error))?.permissions(), 0o600);\n    std::io::Write::write_all(&mut file, reply.compact().as_bytes()).map_err(|error| io(Path::new(directory), error))")
swap('return Err("Successful Cargo child required".into()); }', 'return Err(Fault::new("cargo.receipt.unmatched")); }')
swap("symlink_metadata(&path).map_err(|error| error.to_string())?;", "symlink_metadata(&path).map_err(|error| io(&path, error))?;")
swap('return Err("Bounded private Cargo reply required".into()); }', f'return Err({fault("not-bounded", path="path.display()")}); }}')
swap("read_to_string(&path).map_err(|error| error.to_string())?, status)?;", "read_to_string(&path).map_err(|error| io(&path, error))?, status)?;")
swap('return Err("Cargo receipt transport digest differs".into()); }', f'return Err({internal("transport-digest", "the Cargo receipt transport digest differs")}); }}')
swap('return Err("Cargo receipt artifact directory required".into()) };', f'return Err({internal("directory-missing", "the Cargo receipt artifact directory is required")}) }};')
swap('return Err("Provisional Cargo receipt digest differs".into()); }', f'return Err({internal("provisional-digest", "the provisional Cargo receipt digest differs")}); }}')
swap("open(&path).map_err(|error| error.to_string())?;\n    if let Err(error) = std::io::Write::write_all(&mut file, body.as_bytes()) { let _ = std::fs::remove_file(&path); return Err(error.to_string()); }", "open(&path).map_err(|error| io(&path, error))?;\n    if let Err(error) = std::io::Write::write_all(&mut file, body.as_bytes()) { let _ = std::fs::remove_file(&path); return Err(io(&path, error)); }")
new = re.sub(r"Result<((?:[^<>\n]|<(?:[^<>\n]|<(?:[^<>\n]|<[^<>\n]*>)*>)*>)*?), String>", r"Result<\1, Fault>", new)

edits = []
old_rows, new_rows = source.split("\n"), new.split("\n")
edits.append({"file": f"{BASE}/🦀️.rs", "old": source, "new": new, "count": 1})
table = ",\n".join(f"        {json.dumps('cargo.receipt.' + code)}: {json.dumps({'outcome': outcome, 'en': en, 'de': de}, ensure_ascii=False)}" for code, outcome, en, de in TABLE)
edits.append({"file": f"{BASE}/🧬️schema/receipt-policy.json", "old": '    "Messages": {\n      "type": "object",', "new": '    "Faults": {\n      "type": "object",\n      "const": {\n' + table + '\n      }\n    },\n    "Messages": {\n      "type": "object",', "count": 1})
edits.append({"file": SESSION, "old": '.map_err(|reason| request::message("receiptRefused", &[("reason", reason)]))?;\n        std::env::remove_var', "new": '.map_err(|fault| Voice::of_process(&[]).render(|language| request::sentence(language, "receiptRefused", &[("reason", fault.text(language, receipts::phrase))])))?;\n        std::env::remove_var', "count": 1})
edits.append({"file": SESSION, "old": 'if let Err(reason) = receipts::write_reply(request, directory, &path) { diagnostic_line(&request::message("receiptRefused", &[("reason", reason)])); }', "new": 'if let Err(fault) = receipts::write_reply(request, directory, &path) { diagnostic_line(&Voice::of_process(&[]).render(|language| request::sentence(language, "receiptRefused", &[("reason", fault.text(language, receipts::phrase))]))); }', "count": 1})
edits.append({"file": SESSION, "old": 'Err(reason) => diagnostic_line(&receipts::message("receiptUnavailable", &[("path", path.display().to_string()), ("reason", reason)])),', "new": 'Err(fault) => diagnostic_line(&Voice::of_process(&[]).render(|language| receipts::sentence(language, "receiptUnavailable", &[("path", path.display().to_string()), ("reason", fault.text(language, receipts::phrase))]))),', "count": 1})
edits.append({"file": REQUEST, "old": '''pub fn message(name: &str, values: &[(&str, String)]) -> String {
    let say = |language: &str| values.iter().fold(SCHEMA["definitions"]["Messages"]["const"][language][name].as_str().unwrap_or(name).to_owned(), |text, (key, value)| text.replace(&format!("{{{key}}}"), value));
    format!("{} / {}", say("en"), say("de"))
}''', "new": '''pub fn message(name: &str, values: &[(&str, String)]) -> String {
    format!("{} / {}", sentence("en", name, values), sentence("de", name, values))
}

/// 🗣️ A request message of the schema in one language.
pub fn sentence(language: &str, name: &str, values: &[(&str, String)]) -> String {
    values.iter().fold(SCHEMA["definitions"]["Messages"]["const"][language][name].as_str().unwrap_or(name).to_owned(), |text, (key, value)| text.replace(&format!("{{{key}}}"), value))
}''', "count": 1})
edits.append({"file": SESSION, "old": "receipts::Request, String)>,", "new": "receipts::Request, String)>,", "count": 1})
edits.pop()
head = next(line for line in (HOME / SESSION).read_text(encoding="utf8").split("\n") if line.startswith("use "))
edits.append({"file": SESSION, "whole": True, "old": head, "new": "use semio_framework_repo_outcome::Voice;\n" + head, "count": 1})

tests = (HOME / BASE / "🧪️tests/🦀️.rs").read_text(encoding="utf8")
edits.append({"file": f"{BASE}/🧪️tests/🦀️.rs", "old": tests, "new": tests + """
#[test]
fn faults_render_the_shared_cases_and_every_named_code_has_a_row() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("🩹️faults.json")).unwrap();
    for case in cases["cases"].as_array().unwrap() {
        let fault = decode(case["document"].as_str().unwrap()).unwrap_err();
        assert_eq!(fault.code, case["code"], "{}", case["name"]);
        for language in ["en", "de"] { assert_eq!(fault.text(language, phrase), case[language].as_str().unwrap(), "{}", case["name"]); }
        assert_eq!(fault.outcome(phrase).key(), case["outcome"].as_str().unwrap(), "{}", case["name"]);
    }
    for line in include_str!("../🦀️.rs").lines().filter(|line| !line.contains("Fault::internal(")) {
        for code in line.split('"').filter(|piece| piece.starts_with("cargo.receipt.")) { assert!(phrase(code).is_some(), "{code}"); }
    }
}
""", "count": 1})
sys_path = str(here)
import sys
sys.path.insert(0, sys_path)
from owners import owners, root  # noqa: E402
owned = owners()
crates = {HOME / BASE / "📦️packages/🦀️rust/Cargo.toml"} | owned[HOME / SESSION] | owned[HOME / REQUEST]
if "--apply" not in sys.argv:
    print("checked, nothing written (--apply writes)")
    sys.exit(0)
(here / "receipts.json").write_text(json.dumps({"edits": edits, "crates": sorted(str(crate.relative_to(HOME)) for crate in crates)}, ensure_ascii=False, indent=1) + "\n", encoding="utf8")
print(len(edits), "edits", sorted(str(crate.relative_to(HOME)) for crate in crates))
left = [line.strip()[:150] for line in new.split("\n") if re.search(r'"[A-Z][a-z]+ [a-z]+ [^"]*"|to_string\(\)\)\?|String>', line) and "Fault::internal" not in line]
print(*left, sep="\n")
