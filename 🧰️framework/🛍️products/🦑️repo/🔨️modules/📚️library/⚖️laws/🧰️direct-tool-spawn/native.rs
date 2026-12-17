//! 🛂️ Admits checkout evidence and exposes native process-spawn policy consultation.

#[path = "🦀️.rs"]
mod law;

mod prune;
pub use prune::{Pruned, Pruning};

use law::{LedgerEntry, Runtime, command::{self, Request, raw_law}};
pub use law::command::{Options, checkout::Checkout};
use semio_framework_schema_validator::{OwnedJsonSchemaValidator, ValidationControl};
use std::io::{self, Write};

const REGISTRY_PATH: &str = "🧰️framework/🔨️modules/🏃️process/🧰️tools/🔣️.json";
const RUNTIME_PATH: &str = "🧰️framework/🔨️modules/⚙️runtime/🧭️selection/🟦️.ts";
const LEDGER_PATH: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚖️laws/🧰️direct-tool-spawn/🧾️ledger/🔣️.json";
const LEDGER_SCHEMA: &str = include_str!("🧬️schema/🔣️.json");
const RAW_PATH: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚖️laws/🚷️raw-process-spawn/📒️allowlist/🔣️.json";
const RAW_SCHEMA: &str = include_str!("../🚷️raw-process-spawn/🧬️schema/🔣️.json");
const RAW_AUTHORED: &str = include_str!("../🚷️raw-process-spawn/📒️allowlist/🔣️.json");

#[derive(serde::Deserialize)]
struct Ledger<'a> {
    #[serde(borrow)]
    entries: Vec<LedgerEntry<'a>>,
}

fn runtime_commands(source: &str) -> Option<(usize, Vec<String>)> {
    let (_, runtime) = source.split_once("export const RUNTIME_REGISTRY_V1 = ")?;
    let (runtime, _) = runtime.split_once(" as const;")?;
    let registry: serde_json::Value = serde_json::from_str(runtime).ok()?;
    let runtimes = registry["runtimes"].as_array()?;
    let executable = runtimes.iter().position(|row| row["id"] == "bun")?;
    let commands = runtimes.iter().map(|row| row["executable"].as_str().map(str::to_owned)).collect::<Option<_>>()?;
    Some((executable, commands))
}

fn valid(schema: &str, document: &str, cancelled: &dyn Fn() -> bool) -> bool {
    OwnedJsonSchemaValidator::compile(schema).and_then(|validator| {
        validator.validate_document_observing(document, &ValidationControl::new(100_000), cancelled)
    }).is_ok()
}

/// 🎛️ Selects combined verification or an explicit test-ledger update.
pub enum Command {
    Inspect(Options),
    Prune { accept_new: bool },
}

impl Command {
    /// 🚪️ Admits native switches with the authored prune precedence.
    pub fn parse(arguments: &[String]) -> Result<Option<Self>, &str> {
        if arguments.iter().any(|arg| arg == "--prune") {
            if let Some(invalid) = arguments.iter().find(|arg| !matches!(arg.as_str(), "--prune" | "--accept-new" | "--json" | "--report" | "--strict" | "--sites")) {
                return Err(invalid);
            }
            return Ok(Some(Self::Prune { accept_new: arguments.iter().any(|arg| arg == "--accept-new") }));
        }
        Ok(Options::read_only(arguments).map(Self::Inspect))
    }
}

/// 📜️ Retains the authored checkout documents used by the policy scan.
pub struct Documents {
    ledger: String,
    runtimes: String,
}

impl Documents {
    /// 📖️ Reads bounded checkout documents and confirms embedded policy custody.
    pub fn read(checkout: &Checkout<'_>) -> Option<Self> {
        let registry = checkout.document(REGISTRY_PATH);
        let ledger = checkout.document(LEDGER_PATH);
        let runtimes = checkout.document(RUNTIME_PATH);
        if registry.as_deref()? != semio_framework_tool_registry::SOURCE {
            return None;
        }
        Some(Self { ledger: ledger?, runtimes: runtimes? })
    }

    /// 🔏️ Validates the authored documents and selects both scanner authorities.
    pub fn select<'a>(&'a self, checkout: &Checkout<'_>, cancelled: &dyn Fn() -> bool) -> Option<Consultation<'a>> {
        if checkout.document(RAW_PATH).as_deref()? != RAW_AUTHORED
            || !valid(LEDGER_SCHEMA, &self.ledger, cancelled) || !valid(RAW_SCHEMA, RAW_AUTHORED, cancelled) {
            return None;
        }
        let ledger: Ledger<'a> = serde_json::from_str(&self.ledger).ok()?;
        let allowlist = serde_json::from_str(RAW_AUTHORED).ok()?;
        let (executable, commands) = runtime_commands(&self.runtimes)?;
        Some(Consultation { ledger, allowlist, executable, commands })
    }

    /// 🧷️ Validates the exact test ledger and binds the direct scanner's runtime inputs.
    pub fn prepare_prune(&self, cancelled: &dyn Fn() -> bool) -> Option<Pruning<'_>> {
        if !valid(LEDGER_SCHEMA, &self.ledger, cancelled) { return None; }
        let (executable, commands) = runtime_commands(&self.runtimes)?;
        Some(Pruning { ledger: &self.ledger, executable, commands })
    }
}

/// 📋️ Pairs the ordered Git listings for each source policy.
pub struct Listings<'a> {
    pub direct: &'a [u8],
    pub raw: &'a [u8],
}

/// ⚖️ Combines evidence from the two validated process-spawn policies.
pub struct Consultation<'a> {
    ledger: Ledger<'a>,
    allowlist: raw_law::Allowlist,
    executable: usize,
    commands: Vec<String>,
}

impl Consultation<'_> {
    /// 🗺️ Returns the authored pathspec roots for the raw policy listing.
    pub fn raw_roots(&self) -> &[String] { self.allowlist.roots() }

    /// 🧾️ Renders the policy verdict once both ordered listings have been captured.
    pub fn render(&self, listings: Listings<'_>, options: Options, checkout: &mut Checkout<'_>,
        streams: (impl Write, impl Write), cancelled: &dyn Fn() -> bool,
    ) -> io::Result<Option<i32>> {
        let commands: Vec<_> = self.commands.iter().map(String::as_str).collect();
        let request = Request { direct_listing: listings.direct, raw_listing: listings.raw,
            registry: semio_framework_tool_registry::authored(), ledger: &self.ledger.entries,
            allowlist: &self.allowlist, runtime: Runtime { executable: commands[self.executable], commands: &commands }, options };
        command::consult(request, checkout, streams.0, streams.1, cancelled)
    }
}

#[cfg(test)]
#[path = "🧪️tests/native_runtime.rs"]
mod tests;

#[cfg(test)]
#[path = "🧪️tests/native_prune_route.rs"]
mod route_tests;

#[cfg(test)]
#[path = "🧪️tests/native_prune.rs"]
mod prune_tests;
