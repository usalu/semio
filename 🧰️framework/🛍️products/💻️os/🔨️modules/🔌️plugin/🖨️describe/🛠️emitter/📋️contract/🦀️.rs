//! 📋️ The closed selection of the descriptor emitter: which tool generation a describe or release run reads, how it is pinned to digests and where its publication lives. Every shape is the one of `🧬️schema/🔣️.json`; nothing here reads a file or holds authority.
//! @see ../🧬️schema/🔣️.json

use crate::path::{is_absolute, join, js_length, resolve};
use crate::text::Text;
use semio_framework_hash::sha256_hex;
use semio_framework_io_ordered_json::Json;
use std::sync::OnceLock;

const SCHEMA: &str = include_str!("../🧬️schema/🔣️.json");

/// 🧬️ The constants of `definitions.Protocol` and `definitions.Capabilities`.
pub struct Protocol {
    pub namespace: String,
    pub binary: String,
    pub compilation: String,
    pub pin_binding: String,
    pub maximum_pin_binding_bytes: u64,
    capabilities: Json,
}

/// 🧬️ The protocol constants, read once from the embedded schema.
pub fn protocol() -> &'static Protocol {
    static CELL: OnceLock<Protocol> = OnceLock::new();
    CELL.get_or_init(|| {
        let schema = Json::parse(SCHEMA).expect("the emitter schema is valid JSON");
        let definitions = schema.get("definitions").expect("definitions");
        let constant = |name: &str| definitions.get(name).and_then(|row| row.get("const")).cloned().expect("schema constant");
        let protocol = constant("Protocol");
        let text = |key: &str| protocol.get(key).and_then(Json::as_str).expect("protocol text").to_owned();
        Protocol { namespace: text("namespace"), binary: text("binary"), compilation: text("compilation"), pin_binding: text("pinBinding"), maximum_pin_binding_bytes: protocol.get("maximumPinBindingBytes").and_then(Json::as_f64).expect("limit") as u64, capabilities: constant("Capabilities") }
    })
}

/// 🏗️ The Cargo manifest of the emitter crate, relative to the checkout.
pub const MANIFEST: &str = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/📦️packages/🦀️rust/Cargo.toml";

/// 🎚️ The two build intents.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode { Prototype, Release }

impl Mode {
    pub fn as_str(self) -> &'static str { match self { Mode::Prototype => "prototype", Mode::Release => "release" } }
    pub fn parse(value: &str) -> Option<Self> { match value { "prototype" => Some(Mode::Prototype), "release" => Some(Mode::Release), _ => None } }
}

/// 🖥️ The hosts an emitter is published for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform { Darwin, Linux, Win32 }

impl Platform {
    pub fn as_str(self) -> &'static str { match self { Platform::Darwin => "darwin", Platform::Linux => "linux", Platform::Win32 => "win32" } }
    pub fn parse(value: &str) -> Option<Self> { match value { "darwin" => Some(Platform::Darwin), "linux" => Some(Platform::Linux), "win32" => Some(Platform::Win32), _ => None } }
}

/// 🛠️ Which emitter generation: build intent and host.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Intent { pub mode: Mode, pub platform: Platform }

/// 📌️ A prototype-only expected publication identity: the digests of the binary, its compiler receipt and its receipt index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pin { pub platform: Platform, pub binary_sha256: String, pub receipt_sha256: String, pub index_sha256: String }

/// 🔗️ The durable tool provenance of one described component.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Binding { pub component_sha256: String, pub semantic_sha256: String, pub emitter: Pin }

/// 📁️ A managed artifact selection as data: where it lives, who owns it and how large it may be.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArtifactRequest { pub path: String, pub owner: String, pub maximum_files: u64, pub maximum_bytes: u64 }

/// 📏️ The finite reader extent of a published tool, owned by the artifact storage schemas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArtifactLimits { pub maximum_files: u64, pub maximum_bytes: u64 }

impl Intent {
    pub fn json(&self) -> Json { Json::obj().with("version", Json::Int(1)).with("mode", Json::str(self.mode.as_str())).with("platform", Json::str(self.platform.as_str())) }
}

impl Pin {
    pub fn json(&self) -> Json { self.json_with_mode(Mode::Prototype) }
    pub(crate) fn json_with_mode(&self, mode: Mode) -> Json {
        Json::obj().with("version", Json::Int(1)).with("mode", Json::str(mode.as_str())).with("platform", Json::str(self.platform.as_str())).with("binarySha256", Json::str(&self.binary_sha256)).with("receiptSha256", Json::str(&self.receipt_sha256)).with("indexSha256", Json::str(&self.index_sha256))
    }
}

impl Binding {
    pub fn json(&self) -> Json { Json::obj().with("version", Json::Int(1)).with("componentSha256", Json::str(&self.component_sha256)).with("semanticSha256", Json::str(&self.semantic_sha256)).with("emitter", self.emitter.json()) }
}

impl ArtifactRequest {
    pub fn json(&self) -> Json { Json::obj().with("version", Json::Int(1)).with("path", Json::str(&self.path)).with("owner", Json::str(&self.owner)).with("maximumFiles", Json::Int(self.maximum_files as i64)).with("maximumBytes", Json::Int(self.maximum_bytes as i64)) }
}

/// 🔎️ A digest: 64 lowercase hexadecimal characters and nothing after them.
pub fn is_digest(value: &str) -> bool { value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) }

pub(crate) fn closed<'a>(value: &'a Json, required: &[&str]) -> Option<&'a [(String, Json)]> {
    match value {
        Json::Obj(rows) if rows.len() == required.len() && required.iter().all(|key| rows.iter().any(|(name, _)| name == key)) && rows.iter().all(|(name, _)| required.contains(&name.as_str())) => Some(rows),
        _ => None,
    }
}

pub(crate) fn is_version(value: Option<&Json>) -> bool { matches!(value.and_then(Json::as_f64), Some(number) if number == 1.0) }

pub(crate) fn text<'a>(value: &'a Json, key: &str) -> Option<&'a str> { value.get(key).and_then(Json::as_str) }

fn digest<'a>(value: &'a Json, key: &str) -> Option<&'a str> { text(value, key).filter(|candidate| is_digest(candidate)) }

fn refusal(en: &str, de: &str) -> Text { Text::new(en, de) }

/// 🛠️ Copies closed tool selection DATA without issuing an executable reader.
pub fn read_intent(value: &Json) -> Result<Intent, Text> {
    let parsed = closed(value, &["version", "mode", "platform"]).filter(|_| is_version(value.get("version"))).and_then(|_| Some(Intent { mode: Mode::parse(text(value, "mode")?)?, platform: Platform::parse(text(value, "platform")?)? }));
    parsed.ok_or_else(|| refusal("Closed descriptor emitter intent required", "Geschlossene Absicht des Deskriptor-Emitters erforderlich"))
}

fn read_pin_row(value: &Json) -> Option<Pin> {
    closed(value, &["version", "mode", "platform", "binarySha256", "receiptSha256", "indexSha256"]).filter(|_| is_version(value.get("version")) && text(value, "mode") == Some("prototype"))?;
    Some(Pin { platform: Platform::parse(text(value, "platform")?)?, binary_sha256: digest(value, "binarySha256")?.to_owned(), receipt_sha256: digest(value, "receiptSha256")?.to_owned(), index_sha256: digest(value, "indexSha256")?.to_owned() })
}

/// 📌️ Reads a prototype-only expected publication identity.
pub fn read_pin(value: &Json) -> Result<Pin, Text> {
    read_pin_row(value).ok_or_else(|| refusal("Exact prototype descriptor emitter binary, receipt and index digests required", "Genaue Prüfsummen von Binärdatei, Beleg und Beleg-Index des Prototyp-Deskriptor-Emitters erforderlich"))
}

/// 🎛️ Parses the explicit three-digest selection at the component owner door.
pub fn pin_arguments(value: &str, mode: &str, platform: &str) -> Result<Pin, Text> {
    let parts: Vec<&str> = value.split(':').collect();
    if parts.len() != 3 { return Err(refusal("Expected published emitter selection binarySha256:receiptSha256:indexSha256", "Erwartet wird die Auswahl des veröffentlichten Emitters binarySha256:receiptSha256:indexSha256")); }
    read_pin(&Json::obj().with("version", Json::Int(1)).with("mode", Json::str(mode)).with("platform", Json::str(platform)).with("binarySha256", Json::str(parts[0])).with("receiptSha256", Json::str(parts[1])).with("indexSha256", Json::str(parts[2])))
}

/// 📋️ Selects the exact emitter owner when a prepared prototype has no explicit pin.
pub fn prepared_selection(mode: Mode, pinned: bool, variant: &str) -> Option<(String, Vec<String>)> {
    (matches!(variant, "generation3d" | "stdio-xlsx") && mode == Mode::Prototype && !pinned).then(|| (MANIFEST.to_owned(), vec![protocol().binary.clone()]))
}

/// 📁️ Selects the exact managed tool publication and finite shared reader extent as DATA.
pub fn emitter_request(products_root: &str, intent: &Intent, limits: ArtifactLimits) -> Result<ArtifactRequest, Text> {
    let path = join(&[products_root, "browser", intent.mode.as_str(), "tools", &protocol().namespace, intent.platform.as_str()]);
    if !is_absolute(products_root) || resolve(products_root) != products_root || js_length(&path) > 224 {
        return Err(refusal("Bounded canonical emitter product required", "Begrenztes kanonisches Emitter-Produkt erforderlich"));
    }
    Ok(ArtifactRequest { path, owner: format!("{MANIFEST}:descriptor-emitter"), maximum_files: limits.maximum_files, maximum_bytes: limits.maximum_bytes })
}

/// 📁️ Resolves the content-addressed managed tool generation, using a compact path for its retained blobs.
pub fn pinned_request(products_root: &str, pin: &Pin, limits: ArtifactLimits) -> Result<ArtifactRequest, Text> {
    let original = emitter_request(products_root, &Intent { mode: Mode::Prototype, platform: pin.platform }, limits)?;
    let key = sha256_hex(Json::arr([Json::Int(1), Json::str("prototype"), Json::str(pin.platform.as_str()), Json::str(&pin.binary_sha256), Json::str(&pin.receipt_sha256), Json::str(&pin.index_sha256)]).compact().as_bytes());
    let path = join(&[products_root, "ep", pin.platform.as_str(), &key]);
    if js_length(&join(&[&path, &protocol().compilation, "blobs", &pin.index_sha256])) > 256 {
        return Err(refusal("Bounded canonical pinned emitter product required", "Begrenztes kanonisches angeheftetes Emitter-Produkt erforderlich"));
    }
    Ok(ArtifactRequest { path, ..original })
}

/// 🔗️ Checks the durable tool provenance against the actual descriptor and component hashes.
pub fn read_binding(value: &Json, mode: &str, component_sha256: &str, semantic_sha256: &str) -> Result<Binding, Text> {
    let row = closed(value, &["version", "componentSha256", "semanticSha256", "emitter"]).filter(|_| is_version(value.get("version"))).and_then(|_| Some(Binding { component_sha256: digest(value, "componentSha256")?.to_owned(), semantic_sha256: digest(value, "semanticSha256")?.to_owned(), emitter: read_pin_row(value.get("emitter")?)? }));
    let row = row.ok_or_else(|| refusal("Closed descriptor emitter binding required", "Geschlossene Bindung des Deskriptor-Emitters erforderlich"))?;
    if mode != "prototype" || component_sha256 != row.component_sha256 || semantic_sha256 != row.semantic_sha256 {
        return Err(refusal("Descriptor emitter binding differs from the actual component and descriptor", "Die Bindung des Deskriptor-Emitters weicht von der tatsächlichen Komponente und dem Deskriptor ab"));
    }
    Ok(row)
}

/// 🏷️ Gives Windows its actual executable suffix while retaining the same declared tool identity.
pub fn binary_name(intent: &Intent) -> String { format!("{}{}", protocol().binary, if intent.platform == Platform::Win32 { ".exe" } else { "" }) }

/// 📋️ Declares the fixed emitter and compiler receipt files required before opening the validated reader.
pub fn publication_files(intent: &Intent) -> Vec<String> {
    let compilation = &protocol().compilation;
    vec![".semio-artifact.json".to_owned(), binary_name(intent), format!("{compilation}/receipt.json"), format!("{compilation}/index.json")]
}

/// 🦀️ Declares the emitter's exact neutral Cargo selection before paid configuration consumption.
pub fn cargo_arguments(mode: &str) -> Result<Vec<String>, Text> {
    let mode = Mode::parse(mode).ok_or_else(|| refusal("Build mode must be prototype or release", "Der Build-Modus muss prototype oder release sein"))?;
    Ok(["--profile", mode.as_str(), "--bin", &protocol().binary].map(str::to_owned).to_vec())
}

/// 🧾️ Requires the emitter to report the exact authored actor-preparation capability.
pub fn require_capabilities(stdout: &str) -> Result<(), Text> {
    let observed = Json::parse(stdout).ok_or_else(|| refusal("Descriptor emitter did not report JSON capabilities", "Der Deskriptor-Emitter meldete keine JSON-Fähigkeiten"))?;
    if same_value(&observed, &protocol().capabilities) { Ok(()) } else { Err(refusal("Descriptor emitter does not support the required actor preparation protocol", "Der Deskriptor-Emitter unterstützt das erforderliche Protokoll zur Akteur-Vorbereitung nicht")) }
}

/// ⚖️ Deep equality of two JSON values as JavaScript sees them: numbers by value, objects without key order.
pub fn same_value(left: &Json, right: &Json) -> bool {
    match (left, right) {
        (Json::Obj(a), Json::Obj(b)) => a.len() == b.len() && a.iter().all(|(key, value)| b.iter().find(|(name, _)| name == key).is_some_and(|(_, other)| same_value(value, other))),
        (Json::Arr(a), Json::Arr(b)) => a.len() == b.len() && a.iter().zip(b).all(|(x, y)| same_value(x, y)),
        _ => match (left.as_f64(), right.as_f64()) { (Some(x), Some(y)) => x == y, _ => left == right },
    }
}
