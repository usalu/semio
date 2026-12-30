"""🧪️ Compiles the real ISO 16757 model, helper and check sources with rustc against stubs of the framework and runs the shared table of forgotten entries, the zero test and the perturbation test on them. It does not replace the cargo tests: derives, codecs, the IFC export and the compliance builder are stubs. Usage: python <script> <rustc> <output folder>."""
import copy
import json
import math
from pathlib import Path
import re
import subprocess
import sys
import time

rustc, output = sys.argv[1], Path(sys.argv[2])
root = next(parent for parent in Path(__file__).resolve().parents if (parent / "CLAUDE.md").exists())
subset = next((root / "✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757").glob("🏅*/🔖*/🪆*/✳*"))
snapshot, checks = subset / "🧬️schema/📸️snapshot", subset / "🧬️schema/💡️inferences/⚖️checks"
output.mkdir(parents=True, exist_ok=True)
STANDARD = {"Clone", "Copy", "Debug", "PartialEq", "Eq", "Hash", "Default", "PartialOrd", "Ord"}


def bare(source):
    """🧹️ Drops every attribute and derive of the framework and the inline tests."""
    source = re.sub(r"#\[derive\(([^\]]*)\)\]", lambda found: "#[derive(" + ", ".join(name for name in map(str.strip, found[1].split(",")) if name in STANDARD) + ")]", source)
    source = re.sub(r"#\[(?:value|dsl|state|canonical_json|cfg_attr|artifact_schema)\((?:[^\[\]]|\[[^\]]*\])*\)\]", "", source)
    source = re.sub(r"(?m)^extern crate semio_(?:os_kernel|framework_schema|framework_value_derive).*$", "", source)
    return re.sub(r"#\[cfg\(test\)\]\s*(?:#\[path[^\]]*\]\s*)?mod \w+;", "", source)


def block(source, start):
    """🧱️ The text from `start` to the brace that closes its first open one."""
    begin = source.index(start)
    depth, at = 0, source.index("{", begin)
    while True:
        depth += {"{": 1, "}": -1}.get(source[at], 0)
        at += 1
        if depth == 0:
            return source[begin:at]


def camel(name):
    head, *tail = name.split("_")
    return head + "".join(part.capitalize() for part in tail)



def readers(source):
    """🛬️ JSON readers for the plain records, plain enumerations and tagged variants of one file."""
    written, code = re.sub(r"///[^\n]*", "", source), []
    for name, body in re.findall(r"pub struct (\w+) \{([^{}]*)\}", written):
        if "HashMap" in body:
            continue
        entries = [(field, kind) for line in body.split("\n") for field, kind in re.findall(r"pub (\w+): (.+?)(?=,\s+pub|,?\s*$)", line)]
        reads = ", ".join(f'{field}: value.field("{camel(field)}")' for field, _ in entries)
        code.append(f"impl semio_framework_value::Read for {name} {{ fn read(value: &semio_framework_value::Json) -> Self {{ Self {{ {reads} }} }} }}")
    for name in re.findall(r"pub enum (\w+) \{", written):
        body = block(written, f"pub enum {name} {{")
        inner = body[body.index("{") + 1:-1]
        tagged = re.findall(r"(\w+) \{([^{}]*)\}", inner)
        if tagged:
            tag = "node" if name == "GeometryNode" else "kind"
            arms = " ".join(f'"{variant[0].lower() + variant[1:]}" => Self::{variant} {{ ' + ", ".join(f'{field}: value.field("{camel(field)}")' for field in re.findall(r"(\w+): ", content)) + " }," for variant, content in tagged)
            code.append(f'impl semio_framework_value::Read for {name} {{ fn read(value: &semio_framework_value::Json) -> Self {{ match value.text("{tag}") {{ {arms} other => panic!("{{other}}") }} }} }}')
        elif "(" not in inner:
            arms = " ".join(f'"{variant}" | "{variant[0].lower() + variant[1:]}" => Self::{variant},' for variant in re.findall(r"\b([A-Z]\w*)\b", inner))
            code.append(f'impl semio_framework_value::Read for {name} {{ fn read(value: &semio_framework_value::Json) -> Self {{ match value.string() {{ {arms} other => panic!("{{other}}") }} }} }}')
    return "\n".join(code)


def place(name, text):
    (output / name).parent.mkdir(parents=True, exist_ok=True)
    (output / name).write_text(text)
    return output / name


ordered = (root / "🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🗺️ordered-map/🗂️map-core/🦀️.rs").read_text()
parts = re.split(r"(?=\nimpl<|\nimpl <)", ordered)
kept = [part for part in parts[1:] if not re.search(r"serde|Serialize|RetireOwned|ToValue|FromValue|Drop for", part.split("{")[0])]
value = place("value.rs", '''
use std::cmp::Ordering;
#[derive(Clone, Copy, Debug, PartialEq)] pub enum ValueRefusalKind { InvalidValue, OwnershipLimit }
#[derive(Clone, Debug, PartialEq)] pub struct ValueError(pub String);
impl std::fmt::Display for ValueError { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str(&self.0) } }
impl ValueError { pub fn new(_: ValueRefusalKind, text: impl Into<String>) -> Self { Self(text.into()) } pub fn literal(_: ValueRefusalKind, text: &str) -> Self { Self(text.into()) } }
pub mod native_decoding { pub struct NativeDecodeControl<'a>(pub &'a ()); impl NativeDecodeControl<'_> { pub fn step(&mut self) -> Result<(), super::ValueError> { Ok(()) } } }
#[derive(Clone, Debug, PartialEq, Default)] pub enum DslValue { #[default] Null }
pub mod retained_clone { pub mod ordered_map { pub use crate::map::*; } }
mod map { use super::*; #[allow(unused)] const LIMIT: usize = 16; pub const RETAINED_ORDERED_MAP_PAGE_CAPACITY: usize = 16;
#[derive(Clone, Debug, PartialEq, Eq)] pub struct RetainedOrderedMap<K, V> { pub pages: Vec<Vec<(K, V)>>, pub len: usize }
''' + "".join(kept) + '''
}
#[derive(Clone, Debug)] pub enum Json { Null, Bool(bool), Number(f64), Text(String), List(Vec<Json>), Map(Vec<(String, Json)>) }
impl Json {
    pub fn parse(text: &str) -> Self { let mut at = text.trim_start().as_bytes(); Self::next(&mut at) }
    fn skip(at: &mut &[u8]) { while at.first().is_some_and(|b| b.is_ascii_whitespace() || *b == b',' || *b == b':') { *at = &at[1..]; } }
    fn next(at: &mut &[u8]) -> Self {
        Self::skip(at);
        match at[0] {
            b'n' => { *at = &at[4..]; Self::Null } b't' => { *at = &at[4..]; Self::Bool(true) } b'f' => { *at = &at[5..]; Self::Bool(false) }
            b'"' => { let mut out = Vec::new(); *at = &at[1..]; while at[0] != b'"' { if at[0] == b'\\\\' { *at = &at[1..]; out.push(match at[0] { b'n' => b'\\n', b't' => b'\\t', b'u' => panic!("escape"), c => c }); } else { out.push(at[0]); } *at = &at[1..]; } *at = &at[1..]; Self::Text(String::from_utf8(out).unwrap()) }
            b'[' => { *at = &at[1..]; let mut out = Vec::new(); loop { Self::skip(at); if at[0] == b']' { *at = &at[1..]; return Self::List(out); } out.push(Self::next(at)); } }
            b'{' => { *at = &at[1..]; let mut out = Vec::new(); loop { Self::skip(at); if at[0] == b'}' { *at = &at[1..]; return Self::Map(out); } let Self::Text(name) = Self::next(at) else { panic!("name") }; out.push((name, Self::next(at))); } }
            _ => { let end = at.iter().position(|b| !b"+-.eE0123456789".contains(b)).unwrap_or(at.len()); let number = std::str::from_utf8(&at[..end]).unwrap().parse().unwrap(); *at = &at[end..]; Self::Number(number) }
        }
    }
    pub fn field<T: Read>(&self, name: &str) -> T { let Self::Map(entries) = self else { panic!("{name}") }; T::read(entries.iter().find(|(key, _)| key == name).map_or(&Self::Null, |(_, value)| value)) }
    pub fn text(&self, name: &str) -> &str { let Self::Map(entries) = self else { panic!("{name}") }; entries.iter().find(|(key, _)| key == name).unwrap().1.string() }
    pub fn string(&self) -> &str { let Self::Text(text) = self else { panic!("text {self:?}") }; text }
    pub fn number(&self) -> f64 { let Self::Number(number) = self else { panic!("number {self:?}") }; *number }
}
pub trait Read { fn read(value: &Json) -> Self; }
impl Read for String { fn read(value: &Json) -> Self { value.string().into() } }
impl Read for bool { fn read(value: &Json) -> Self { matches!(value, Json::Bool(true)) } }
impl Read for f64 { fn read(value: &Json) -> Self { value.number() } }
macro_rules! whole { ($($kind:ty)*) => { $(impl Read for $kind { fn read(value: &Json) -> Self { value.number() as $kind } })* } }
whole!(i8 u32 u64 i64);
impl Read for DslValue { fn read(_: &Json) -> Self { Self::Null } }
impl<T: Read> Read for Option<T> { fn read(value: &Json) -> Self { if matches!(value, Json::Null) { None } else { Some(T::read(value)) } } }
impl<T: Read> Read for Vec<T> { fn read(value: &Json) -> Self { let Json::List(items) = value else { panic!("list {value:?}") }; items.iter().map(T::read).collect() } }
impl<T: Read> Read for Box<T> { fn read(value: &Json) -> Self { Box::new(T::read(value)) } }
impl Read for [f64; 3] { fn read(value: &Json) -> Self { Vec::<f64>::read(value).try_into().unwrap() } }
impl<V: Read> Read for map::RetainedOrderedMap<String, V> { fn read(value: &Json) -> Self { let Json::Map(entries) = value else { panic!("map") }; let mut out = Self::default(); for (name, entry) in entries { out.cold_insert(name.clone(), V::read(entry)); } out } }
''')
results = (root / "✏️s/🔌️plugins/📕️norm/⚖️compliance/✅️check-results/🦀️.rs").read_text()
numbers = re.findall(r'c\("([^"]+)".*?Number\(([\d.]+)\)', (root / "✏️s/🔌️plugins/📕️norm/⚖️compliance/📜️annex-and-tables/🔖️ndp/🗃️table/iso16757/🦀️.rs").read_text())
compliance = place("compliance.rs", "const NUMBERS: &[(&str, f64)] = &[" + ", ".join(f'("{name}", {float(number)})' for name, number in numbers) + "];" + '''
#[derive(Clone, Debug, PartialEq)] pub struct LocalizedText { pub locale: String, pub text: String }
impl LocalizedText { pub fn new(locale: impl Into<String>, text: impl Into<String>) -> Self { Self { locale: locale.into(), text: text.into() } } }
''' + "".join(bare("#[derive(Clone, Copy, Debug, PartialEq)]\n" * (name in ("CheckStatus", "RemedyBound")) + "#[derive(Clone, Debug, PartialEq)]\n" * (name not in ("CheckStatus", "RemedyBound")) + re.sub(r"///[^\n]*", "", block(results, f"pub {name if ' ' in name else ('enum ' if name in ('CheckStatus', 'RemedyBound') else 'struct ') + name} {{"))) + "\n" for name in ("CheckStatus", "RemedyBound", "LocalizedCopy", "SubjectRef", "Remedy")) + '''
impl semio_framework_value::Read for LocalizedText { fn read(value: &semio_framework_value::Json) -> Self { Self { locale: value.field("locale"), text: value.field("text") } } }
#[derive(Clone, Copy, Debug, PartialEq)] pub enum QuantityKind { Dimensionless, Length, Volume, Temperature }
pub enum UnitId { Celsius }
impl UnitId { pub fn from_si(self, value: f64) -> f64 { value - 273.15 } }
#[derive(Clone, Copy, Debug, PartialEq)] pub struct Quantity { pub kind: QuantityKind, pub value: f64 }
impl Quantity { pub fn new(kind: QuantityKind, value: f64) -> Self { Self { kind, value } } }
#[derive(Clone, Debug, PartialEq)] pub struct ClauseId { pub family: String, pub part: String, pub section: String }
impl ClauseId { pub fn new(family: impl Into<String>, part: impl Into<String>, section: impl Into<String>) -> Self { Self { family: family.into(), part: part.into(), section: section.into() } } }
#[derive(Clone, Copy, Debug, PartialEq)] pub enum AnnexChoice { En, De }
#[derive(Clone, Debug, PartialEq)] pub enum NormError { IncompleteInput { field: String }, OutOfScope { clause: ClauseId }, InvalidValue { field: String, reason: String } }
impl std::fmt::Display for NormError { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "{self:?}") } }
impl std::error::Error for NormError {}
''' + re.sub(r"///[^\n]*", "", block(results, "impl LocalizedCopy {").replace(block(results, "    pub fn resolve(&self"), "") + block(results, "impl SubjectRef {") + block(results, "impl Remedy {") + block(results, "fn ratio(")) + '''
const UTILIZATION_CAP: f64 = 1.0e6;
fn within_limit(utilization: f64) -> bool { utilization <= 1.0 + 1.0e-9 }
fn limit_status(utilization: f64) -> CheckStatus { if within_limit(utilization) { CheckStatus::Pass } else { CheckStatus::Fail } }
#[derive(Clone, Debug)] pub struct CheckResult { pub id: String, pub part: String, pub clause: ClauseId, pub subject: SubjectRef, pub title: LocalizedCopy, pub explanation: LocalizedCopy, pub status: CheckStatus, pub computed: Quantity, pub limit: Quantity, pub utilization: f64, pub annex: AnnexChoice, pub remedies: Vec<Remedy> }
pub struct CheckBuilder(CheckResult);
impl CheckResult { pub fn assess(id: impl Into<String>, part: impl Into<String>, clause: ClauseId, subject: SubjectRef, title: LocalizedCopy) -> CheckBuilder {
    let zero = Quantity::new(QuantityKind::Dimensionless, 0.0);
    CheckBuilder(Self { id: id.into(), part: part.into(), clause, subject, title, explanation: LocalizedCopy::new("", ""), status: CheckStatus::Pass, computed: zero, limit: zero, utilization: 0.0, annex: AnnexChoice::En, remedies: Vec::new() }) } }
impl CheckBuilder {
    pub fn utilization(mut self, computed: Quantity, limit: Quantity) -> Self { self.0.computed = computed; self.0.limit = limit; self.0.utilization = ratio(computed.value, limit.value); self.0.status = limit_status(self.0.utilization); self }
    pub fn minimum(mut self, computed: Quantity, minimum: Quantity) -> Self { self.0.computed = computed; self.0.limit = minimum; self.0.utilization = if minimum.value <= 0.0 { 0.0 } else { ratio(minimum.value, computed.value) }; let passes = computed.value >= minimum.value || within_limit(self.0.utilization); self.0.status = if passes { CheckStatus::Pass } else { CheckStatus::Fail }; self }
    pub fn informative(mut self, value: Quantity) -> Self { self.0.computed = value; self.0.status = CheckStatus::Info; self }
    pub fn evidence_only(mut self, status: CheckStatus) -> Self { let zero = Quantity::new(QuantityKind::Dimensionless, 0.0); self.0.computed = zero; self.0.limit = zero; self.0.utilization = 0.0; self.status(status) }
    pub fn status(mut self, status: CheckStatus) -> Self { self.0.status = status; self }
    pub fn annex(mut self, annex: AnnexChoice) -> Self { self.0.annex = annex; self }
    pub fn explanation(mut self, explanation: LocalizedCopy) -> Self { self.0.explanation = explanation; self }
    pub fn remedy(mut self, remedy: Remedy) -> Self { self.0.remedies.push(remedy); self }
    pub fn not_applicable(mut self, reason: LocalizedCopy) -> Self { self.0.explanation = reason; self.0.utilization = 0.0; self.status(CheckStatus::NotApplicable) }
    pub fn build(self) -> CheckResult { self.0 }
}
impl CheckResult { pub fn citing(self, _: &[&str]) -> Self { self } }
pub fn ndp_number(id: &str, _: AnnexChoice) -> f64 { NUMBERS.iter().find(|row| row.0 == id).expect(id).1 }
pub fn drain_ndp_reads() -> Vec<&'static str> { Vec::new() }
''' + block((root / "✏️s/🔌️plugins/📕️norm/⚖️compliance/🙅️refusal/🦀️.rs").read_text(), "pub fn german_number(") + '''
#[derive(Default)] pub struct CheckReport { pub checks: Vec<CheckResult> }
impl CheckReport { pub fn push(&mut self, check: CheckResult) { self.checks.push(check); } pub fn extend(&mut self, checks: impl IntoIterator<Item = CheckResult>) { self.checks.extend(checks); } }
''')
mounts = {"catalogue_core": "🧱️catalogue-core", "part_1": "📚️part-1-catalogue", "part_4": "📖️part-4-dictionary", "part_5": "🔄️part-5-exchange", "part_2": "📐️part-2-geometry"}
for path in snapshot.glob("📐️part-2-geometry/*/🦀️.rs"):
    place(f"model/part_2/{path.parent.name}/🦀️.rs", bare(path.read_text()))
for module, folder in mounts.items():
    source = bare((snapshot / folder / "🦀️.rs").read_text())
    place(f"model/{module}/🦀️.rs", source + "\n" + readers(source.replace("pub struct CatalogueId(pub String);", "")) + ("\nimpl semio_framework_value::Read for CatalogueId { fn read(value: &semio_framework_value::Json) -> Self { Self(value.string().into()) } }" if module == "catalogue_core" else ""))
whole = bare((snapshot / "🦀️.rs").read_text())
record = "#[derive(Clone, Debug, PartialEq)]\n" + block(whole, "pub struct Iso16757Snapshot {")
model = place("model.rs", "extern crate self as semio_s_artifact_norm_iso16757_model;\nuse semio_s_plugin_norm_compliance::LocalizedText;\n" + "".join(f'#[path = "model/{module}/🦀️.rs"] pub mod {module};\n' for module in mounts)
    + "pub use catalogue_core::{Cardinality, CatalogueId, CatalogueUnit, CatalogueValue, DictionaryRef, DimensionSignature, ExtensionBag, IdMap, Lifecycle, Names, NullState};\n" + record + "\n" + block(whole, "impl Iso16757Snapshot {") + "\n" + readers(record.replace("crate::", "")) + "\nimpl Default for Iso16757Snapshot { fn default() -> Self { Self::reference_fixture() } }\n")
for path in checks.rglob("🦀️.rs"):
    place(f"checks/{path.relative_to(checks)}", bare(path.read_text()))
library = checks / "🧰️check-builders/🧩️parts/🦀️.rs"
names = [name.strip() for name in re.search(r"pub use super::ifc_library::\{([^}]*)\}", library.read_text())[1].split(",")]
place("checks/🧰️check-builders/🧩️parts/🏛️ifc/🦀️.rs", "#[derive(Debug)] pub enum IfcLibraryError { ManufacturerId(String), ManufacturerName(String), Document(String), Other }\nimpl IfcLibraryError { pub fn messages(&self) -> (String, String) { Default::default() } }\npub fn export_ifc_step(_: &semio_s_artifact_norm_iso16757_model::part_1::Catalogue) -> Result<String, IfcLibraryError> { Ok(String::new()) }\npub fn ifc_notices() {}\n"
    + "".join(f"pub const {name}: usize = 0;\n" if name.isupper() else f"pub struct {name};\n" for name in names if name not in ("IfcLibraryError", "export_ifc_step", "ifc_notices")))
hashes = root / "🧰️framework/🔨️modules/🔏️hash/🦀️.rs"
driver = place("driver.rs", '''
use semio_framework_value::{Json, Read};
fn main() {
    for path in std::env::args().skip(1) {
        let Json::List(documents) = Json::parse(&std::fs::read_to_string(path).unwrap()) else { panic!("list") };
        for document in &documents {
            let report = semio_s_artifact_norm_iso16757_checks::evaluate_all(&semio_s_artifact_norm_iso16757_model::Iso16757Snapshot::read(document));
            for row in &report.checks {
                let named = row.explanation.en.contains(&row.subject.path) && row.explanation.de.contains(&row.subject.path);
                println!("{}\\t{:?}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}\\t{}", row.id, row.status, row.subject.path, row.computed.value, row.limit.value, row.utilization, named, row.remedies.iter().any(|remedy| remedy.applicable), row.remedies.len(), row.explanation.en, row.explanation.de, row.remedies.iter().map(|remedy| format!("{}|{}|{}", remedy.target.path, remedy.applicable, remedy.required.value)).collect::<Vec<_>>().join(";"), [&row.title, &row.subject.label, &row.explanation].into_iter().chain(row.remedies.iter().flat_map(|remedy| [&remedy.target.label, &remedy.action])).map(|text| format!("{}\\u{1f}{}", text.en, text.de)).collect::<Vec<_>>().join("\\u{1e}"));
            }
            println!("--");
        }
    }
}
''')
crates = [("semio_framework_value", value), ("semio_framework_hash", hashes), ("semio_s_plugin_norm_compliance", compliance), ("semio_s_artifact_norm_iso16757_model", model),
    ("semio_s_artifact_norm_iso16757_checks_common", output / "checks/🧰️check-builders/🦀️.rs"), ("semio_s_artifact_norm_iso16757_checks_part1", output / "checks/📈️part1/🦀️.rs"), ("semio_s_artifact_norm_iso16757_checks", output / "checks/🦀️.rs")]
built = []
for name, path in [*crates, ("driver", driver)]:
    kind, target = ("bin", output / "driver") if name == "driver" else ("rlib", output / f"lib{name}.rlib")
    lint = ["-Aunused", "-Adead_code"] if "checks" not in name else ["-Adead_code"]
    subprocess.run([rustc, "--edition", "2024", f"-Copt-level={(sys.argv[3:] or [1])[0]}", *lint, "--crate-type", kind, "--crate-name", name, "-L", str(output), *[part for crate, file in built for part in ("--extern", f"{crate}={file}")], str(path), "-o", str(target)], check=True)
    built.append((name, target))
print("compiled", len(crates), "crates and the driver")


def run(documents):
    """🏃️ One list of rows per document."""
    batch = place("batch.json", json.dumps(documents, ensure_ascii=False))
    text = subprocess.run([str(output / "driver"), str(batch)], check=True, capture_output=True, text=True).stdout
    return [[line.split("\t") for line in part.strip("\n").split("\n") if line] for part in text.split("--\n")[:-1]]


def edited(edits, start=None):
    document = copy.deepcopy(start or base)
    for at, entry in edits:
        *parents, last = [int(part) if part.isdigit() else part for part in at.split("/")[1:]]
        owner = document
        for part in parents:
            owner = owner[part]
        owner[last]
        owner[last] = entry
    return document


def leaves(node, at=""):
    if isinstance(node, dict):
        return [found for name, entry in node.items() for found in leaves(entry, f"{at}/{name}")]
    if isinstance(node, list):
        return [found for index, entry in enumerate(node) for found in leaves(entry, f"{at}/{index}")]
    return [(at, node)] if node is not None else []


SPELLED = {"pass": "Pass", "fail": "Fail", "unverifiedBasis": "UnverifiedBasis", "info": "Info"}
german = json.loads((subset / "🧪️tests/🧫️fixtures/📣️german-reports/🔣️.json").read_text())


def entered(node):
    """⌨️ Every entered text of three or more letters; the choices of the schema are not names."""
    if isinstance(node, str):
        return {node} if len(node) > 2 else set()
    entries = node if isinstance(node, list) else [entry for key, entry in node.items() if key not in ("kind", "node", "operator")] if isinstance(node, dict) else []
    return {name for entry in entries for name in entered(entry)}


def without_names(text, names):
    """🫥️ `text` without what stands in quotation marks, without paths and without `names` as whole words, longest first."""
    text = " ".join(token for token in re.sub(r"'.*?'(?!\w)|'", " ", text).split() if not re.match(r"[^\W\d_](?:.*\[|.*(?<=[^\W\d_])\.[^\W\d_])|[^\W\d_]\.[^\W\d_]", token.strip("()„“,;:.")))
    for name in sorted(names, key=len, reverse=True):
        if name in text:
            text = re.sub(rf"(?<!\w){re.escape(name)}(?!\w)", " ", text)
    return text


def leaks(text, names):
    """🔎️ The English words and numbers with a decimal point in a German text."""
    found = []
    for token in (part.strip(".") for part in re.split(r"[\s()„“,;:/|=]", without_names(text, names))):
        if token.startswith("§") or re.search(r"[a-zäöüß][A-ZÄÖÜ]", token):
            continue
        found += [token] * bool(re.search(r"\d\.\d", token)) + [word for word in re.findall(r"[^\W\d_]+", token) if word.lower() in german["english"]]
    return found


def german_faults(document, rows):
    """🇩🇪️ Every fault in the German texts of one report."""
    names, faults = entered(document), set()
    for row in rows:
        for en, de in (text.split("\x1f") for text in row[12].split("\x1e")):
            same = en == de and de not in german["both"] and any(len(word) > 2 for word in re.findall(r"[^\W\d_]+", without_names(de, names)))
            if same or leaks(de, names):
                faults.add((row[0], *leaks(de, names), de))
    return faults


CHOICES = re.compile(r"/(kind|node|operator|editionProfile)$|/exchangeProcess$")
table = subset / "🧪️tests/🧫️fixtures/🕳️forgotten-entries/🔣️.json"
cases = json.loads(table.read_text())
base = json.loads((table.parent / cases["document"]).read_text())
failed = 0
for case, rows in zip(cases["cases"], run([edited([(edit["at"], edit["value"]) for edit in case["edits"]]) for case in cases["cases"]])):
    for want in case["expect"]:
        found = [row for row in rows if row[0] == want["check"]]
        holds = len(found) == 1 and found[0][1] == SPELLED[want["status"]] and want["path"] in (None, found[0][2]) and (want["status"] != "unverifiedBasis" or (float(found[0][5]) == 0 and found[0][6] == "true" and found[0][8] != "0"))
        failed += not holds
        if not holds:
            print("FAIL", case["id"], want, found)
print(len(cases["cases"]), "cases,", failed, "rows differ from the table")
spoken = json.loads((subset / "🧪️tests/🧫️fixtures/🗣️error-words/🔣️.json").read_text())["cases"]
unspoken = 0
for case, rows in zip(spoken, run([edited([(edit["at"], edit["value"]) for edit in case["edits"]]) for case in spoken])):
    for want in case["expect"]:
        found = [row for row in rows if row[0] == want["check"]]
        if len(found) != 1 or want["en"] not in found[0][9] or want["de"] not in found[0][10] or want["en"] in found[0][10]:
            unspoken += 1
            print("FAIL", case["id"], want, found)
print(len(spoken), "error cases,", unspoken, "rows without the cause in both languages")
words = json.loads((subset / "🧪️tests/🧫️fixtures/🔤️script-names/🔣️.json").read_text())
scripts = [(kind, f"{entry} * 10 + 50" if kind == "allowed" else entry, entry if kind == "allowed" else "dn") for kind in ("allowed", "refused", "notRun") for entry in words[kind]]
misjudged = []
for (kind, source, name), rows in zip(scripts, run([edited([("/partNumberRule/source", source), ("/partNumberInputs", {name: {"kind": "decimal", "value": 50.0}})]) for _, source, name in scripts])):
    (number,), (safety,) = ([row for row in rows if row[0] == check] for check in ("iso16757.5.6.10.partNumber", "iso16757.5.8.scriptSafety"))
    holds = {"allowed": "'550'" in number[9] and safety[1] == "Info", "refused": "a file, network or import call" in number[9] and number[1] == safety[1] == "Fail", "notRun": number[1] == "Fail" and "neither a number" in number[9]}[kind]
    if not holds or (kind == "refused") != bool(re.search(r"\b(?:fetch|fs|import|require)\b", source)):
        misjudged.append((kind, source, number, safety))
print(len(scripts), "scripts judged by whole words, as Python's word boundaries judge them; other than the table:", misjudged)
offers = json.loads((subset / "🧪️tests/🧫️fixtures/🩹️part-number-remedies/🔣️.json").read_text())
useless = []
for case in offers["cases"]:
    start = edited([(edit["at"], edit["value"]) for edit in case["edits"]])
    raised = [("/" + want["path"].replace(".", "/"), want["required"]) for want in case["remedies"] if want["applicable"]]
    before, after = ([row for row in rows if row[0] == offers["check"]][0] for rows in run([start, edited(raised, start)]))
    shown = [(path, applicable == "true", float(required)) for path, applicable, required in (remedy.split("|") for remedy in before[11].split(";"))]
    if before[1] != "Fail" or shown != [(want["path"], want["applicable"], float(want.get("required", 0))) for want in case["remedies"]] or raised and after[1] == "Fail":
        useless.append((case["id"], before, after[1]))
print(len(offers["cases"]), "part number errors, offers other than the table or a raised limit without effect:", useless)
wholes = json.loads((subset / "🧪️tests/🧫️fixtures/🔟️whole-part-numbers/🔣️.json").read_text())
rounded = []
numbered = [edited([("/partNumberRule/source", case["source"]), ("/partNumberInputs/dn", {"kind": "decimal", "value": case["dn"]})]) for case in wholes["cases"]]
for case, document, rows in zip(wholes["cases"], numbered, run(numbered)):
    (row,) = [row for row in rows if row[0] == wholes["check"]]
    exact = json.loads(subprocess.run([sys.executable, str(subset / "🔮️oracles/🚦️check-outcome/🐍️.py")], input=json.dumps(document), check=True, capture_output=True, text=True).stdout)["checks"]
    (judged,) = [entry for entry in exact if entry["id"] == wholes["check"]]
    if "partNumber" in case:
        holds = row[1] == "Info" and all(f"'{case['partNumber']}'" in text for text in row[9:11])
    else:
        holds = row[1] == "UnverifiedBasis" and row[2] == wholes["openPath"] and f"gives {case['notWhole']['en']}," in row[9] and f"ergibt {case['notWhole']['de']}," in row[10] and row[7] == "false" and row[8] != "0"
    if not holds or SPELLED[judged["status"]] != row[1] or judged["path"] != row[2]:
        rounded.append((case["id"], row, judged))
print(len(wholes["cases"]), "script results, rows other than the table or the exact Python calculation:", rounded)
decimals = json.loads((subset / "🧪️tests/🧫️fixtures/🔢️decimal-tokens/🔣️.json").read_text())["cases"]
cut = []
for case, rows in zip(decimals, run([edited([(edit["at"], edit["value"]) for edit in case["edits"]]) for case in decimals])):
    for want in case["expect"]:
        (row,) = [row for row in rows if row[0] == want["check"]]
        if (float(row[3]) > 0) != want["known"]:
            cut.append((case["id"], row[0], row[3], row[9]))
print(len(decimals), "documents with decimal values, tokens other than the table:", cut)
print(len(german["samples"]), "German samples, judged otherwise:", [sample["id"] for sample in german["samples"] if leaks(sample["text"], sample["names"]) != sample["found"]])
stored = [tree for path in sorted(subset.rglob("*.json")) if isinstance(tree := json.loads(path.read_text()), dict) and {"catalogue", "geometry", "partNumberRule"} <= set(tree)]
tables = [(folder := subset / "🧪️tests/🧫️fixtures" / name, json.loads((folder / "🔣️.json").read_text())) for name in german["tables"]]
altered = [edited([(edit["at"], edit["value"]) for edit in case["edits"]], json.loads((folder / rows["document"]).read_text())) for folder, rows in tables for case in rows["cases"]]
faults = sorted({fault for tree, rows in zip(stored + altered, run(stored + altered)) for fault in german_faults(tree, rows)})
print(len(stored), "stored and", len(altered), "edited documents, German texts with an English word or a decimal point:", len(faults))
for fault in faults:
    print("  GERMAN", *fault, sep=" | ")
reference, document = run([base, json.loads((table.parent / "📄️document.json").read_text())])
print("reference document:", len(reference), "rows, not passed:", [row[:2] for row in reference if row[1] not in ("Pass", "NotApplicable", "Info")])
oracle = {row["id"]: row for row in json.loads(subprocess.run([sys.executable, str(subset / "🔮️oracles/🚦️check-outcome/🐍️.py"), str(table.parent / "📄️document.json")], check=True, capture_output=True, text=True).stdout)["checks"]}
differ = [(name, row["status"], [found[1:3] for found in document if found[0] == name]) for name, row in oracle.items() if [found[1] for found in document if found[0] == name] != [SPELLED[row["status"]]]]
print("document with forgotten entries:", len(oracle), "oracle rows, differing:", differ)
emptied = [(at, type(entry)()) for at, entry in leaves(base) if entry and not isinstance(entry, bool) and not CHOICES.search(at)]
silent = []
for (at, _), rows in zip(emptied, run([edited([change]) for change in emptied])):
    worse = [row for row in rows if row[1] in ("Fail", "UnverifiedBasis") and row[:2] not in [known[:2] for known in reference]]
    if not worse:
        silent.append(at)
print(len(emptied), "entries emptied one at a time; without a new open or failed row:", len(silent))
print("\n".join("  " + at for at in silent))


def perturbed(entry):
    return entry + "__pert" if isinstance(entry, str) else (not entry) if isinstance(entry, bool) else entry + 1 if isinstance(entry, int) else entry * 1.35 + 0.01 if entry else 1.0


def broken():
    """💔️ The edits of `Iso16757Snapshot::broken_fixture`."""
    document = copy.deepcopy(base)
    catalogue, wrong = document["catalogue"], {"kind": "decimal", "value": 999.0}
    catalogue["metadata"]["names"]["alternatives"] = [{"locale": "de", "text": "Demo TGA-Katalog"}]
    product = catalogue["products"][0]
    product["names"]["alternatives"] = [{"locale": "fr", "text": "CV-50"}]
    product["variants"][0]["geometryId"] = "geom.missing"
    product["variants"][0]["parameterValues"]["dn"] = wrong
    document["selection"]["constraints"][0]["value"] = wrong
    catalogue["productIndexes"].append({"id": "index-cv50-dup", "productId": "product-cv", "variantId": "variant-50", "searchTags": ["dup"]})
    catalogue["compositions"]["product-cv"] = [{"componentProductId": "product-cv", "quantity": 1}]
    document["geometry"]["objects"][min(document["geometry"]["objects"])]["spaces"] = [{"id": "installation", "kind": "installation", "bounds": {"min": [0.0, 0.0, 0.0], "max": [0.01, 0.01, 0.01]}}]
    document["partNumberInputs"]["dn"] = {"kind": "decimal", "value": 40.0}
    document["scriptLimits"] = {"maxSteps": 0, "maxRecursion": 0, "timeoutMs": 0}
    document["exchangeProcess"] = "integrateIntoSystem"
    document["dictionary"]["relationships"].append({"id": "rel-dangling", "kind": "hasPart", "sourceId": "subject-valve", "targetId": "subject-missing", "cardinality": {"min": 1, "max": 1}})
    return document


def signature(rows):
    return [(row[0], row[1], *(round(float(number) * 1e6) for number in row[3:6])) for row in rows]


inert = []
for label, start in (("reference", base), ("broken", broken())):
    moved = [(at, perturbed(entry)) for at, entry in leaves(start) if not CHOICES.search(at) and not re.search(r"/(names|definition)/|/partNumberRule/source$", at)]
    before, *after = run([start, *(edited([change], start) for change in moved)])
    still = [at for (at, _), rows in zip(moved, after) if signature(rows) == signature(before)]
    print(label, "document:", len(before), "rows,", sum(row[1] == "Fail" for row in before), "failed, without any remedy:", [row[0] for row in before if row[1] == "Fail" and row[8] == "0"], "-", len(moved), "entries changed one at a time, without any changed row:", still)
    inert += still


def range_documents():
    """🚧️ The table of entries beyond the model, built like `🚧️model-range/🦀️.rs`."""
    def shaped(document, name, shape):
        document["geometry"]["objects"][name] = {**copy.deepcopy(document["geometry"]["objects"][limits["objects"]]), "id": name, "shape": shape, "symbolic": None, "parameterBindings": {}}

    for case in limits["cases"]:
        document = copy.deepcopy(base)
        if "shape" in case:
            shaped(document, "x", case["shape"])
        if "references" in case:
            count, times = case["references"]["count"], case["references"]["times"]
            shaped(document, "x-0", limits["shape"]["children"][0])
            for step in range(1, count):
                node = {"node": "reference", "geometryId": f"x-{step - 1}"}
                shaped(document, "x" if step + 1 == count else f"x-{step}", node if times == 1 else {"node": "boolean", "operator": "Union", "children": [node] * times})
        if "script" in case:
            script = case["script"]
            document["partNumberRule"]["source"] = script["open"] * script["times"] + script["middle"] + script["close"] * script["times"]
        yield case, edited([(edit["at"], edit["value"]) for edit in case["edits"]], document)
    start = copy.deepcopy(base)
    shaped(start, "x", limits["shape"])
    for at, entry in leaves(start):
        if isinstance(entry, (int, float)) and not isinstance(entry, bool):
            for value in limits["extremes"]["real" if isinstance(entry, float) else "whole"]:
                yield {"id": f"{at} = {value}", "expect": []}, edited([(at, value)], start)


limits = json.loads((subset / "🧪️tests/🧫️fixtures/🚧️model-range/🔣️.json").read_text())
ranged, beyond = list(range_documents()), []
started = time.monotonic()
for (case, document), rows in zip(ranged, run([document for _, document in ranged])):
    beyond += [(case["id"], *fault) for fault in german_faults(document, rows)]
    beyond += [(case["id"], row[0], row[3:6]) for row in rows if not all(math.isfinite(float(number)) for number in row[3:6])]
    for want in case["expect"]:
        found = [row for row in rows if row[0] == want["check"]]
        if [row[1:3] for row in found] != [[SPELLED[want["status"]], want["path"]]] or (want["status"] == "unverifiedBasis" and found[0][6] != "true"):
            beyond.append((case["id"], want, found))
print(f"{len(ranged)} documents at or beyond the range of the model in {time.monotonic() - started:.1f} s, not finite, not German or other than the table:", beyond)
sys.exit(bool(failed or unspoken or faults or differ or inert or beyond))
