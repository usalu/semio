//! 📏️ Resolves the repository storage ledger from its authored partition policy.

use semio_framework_schema_validator::{parse_bounded_buffer, JsonBufferBounds, JsonValue, OwnedJsonSchemaValidator, SchemaError};
use std::collections::BTreeMap;
use std::sync::LazyLock;

#[path = "🛡️floor/🦀️.rs"]
pub mod floor;

fn document(source: &str) -> JsonValue {
    parse_bounded_buffer(source, JsonBufferBounds::for_bytes(source.len()), &|| false).expect("authored storage schema")
}

fn field(value: &JsonValue, key: &str) -> u64 { value[key].as_u64().expect("authored storage integer") }

static SCHEMA: LazyLock<JsonValue> = LazyLock::new(|| document(include_str!("🧬️schema/🔣️.json")));
static VALIDATOR: LazyLock<OwnedJsonSchemaValidator> = LazyLock::new(|| OwnedJsonSchemaValidator::compile_value(&SCHEMA).expect("repository budget schema"));

static POLICY: LazyLock<JsonValue> = LazyLock::new(|| document(include_str!("🔣️policy.json")));

/// 📦️ Physical and logical bounds of an admitted repository partition.
#[derive(Debug, PartialEq, Eq)]
pub struct PartitionBudget {
    pub directory: String,
    pub capacity_bytes: u64,
    pub maximum_logical_bytes: u64,
    pub maximum_artifact_bytes: u64,
    pub filesystem_bytes: u64,
}

/// 🧮️ The complete reservation and remaining headroom across repository partitions.
#[derive(Debug, PartialEq, Eq)]
pub struct RepositoryBudget {
    pub maximum_bytes: u64,
    pub maximum_control_bytes: u64,
    pub partition_bytes: u64,
    pub headroom_bytes: u64,
    pub partitions: BTreeMap<String, PartitionBudget>,
}

/// 🚦️ Reports an invalid declaration or interruption during admission.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BudgetError { Invalid, Cancelled }

fn overlap(a: &str, b: &str) -> bool {
    a == b || a.strip_prefix(b).is_some_and(|tail| tail.starts_with('/')) ||
        b.strip_prefix(a).is_some_and(|tail| tail.starts_with('/'))
}

fn partition_applies(id: &str, platform: &str) -> bool { id != "darwinCompilerParent" || platform == "macos" }

fn short_rooted(row: &JsonValue) -> bool { row["placement"].as_str() == Some("short-root") }

impl RepositoryBudget {
    /// 🔒️ The partitions the authored policy marks `essential`: every read needs their published receipt, and a partition without the mark keeps its authored capacity when it is missing.
    pub fn essential_partitions() -> impl Iterator<Item = &'static str> {
        POLICY["partitions"].as_object().expect("authored cache partitions").iter().filter(|(id, row)| partition_applies(id, std::env::consts::OS) && row["essential"] == true).map(|(id, _)| id)
    }

    /// 📖️ Reads a bounded policy.
    pub fn read(source: &str, cancelled: &dyn Fn() -> bool) -> Result<Self, BudgetError> {
        if cancelled() { return Err(BudgetError::Cancelled); }
        let value = parse_bounded_buffer(source, JsonBufferBounds::for_bytes(262144), cancelled)
            .map_err(|_| if cancelled() { BudgetError::Cancelled } else { BudgetError::Invalid })?;
        Self::project(&value, cancelled)
    }

    /// 🗺️ Enumerates the authored checkout-relative directories used to observe existing partition receipts: partitions placed below the machine-local short root of the checkout (`placement` `short-root`) are no part of the checkout and are not listed.
    pub fn partition_directories() -> impl Iterator<Item = (&'static str, &'static str)> {
        Self::partition_directories_for_platform(std::env::consts::OS)
    }

    fn partition_directories_for_platform(platform: &str) -> impl Iterator<Item = (&'static str, &'static str)> + '_ {
        POLICY["partitions"].as_object().expect("authored cache partitions").iter()
            .filter(move |(id, row)| partition_applies(id, platform) && !short_rooted(row))
            .map(|(id, row)| (id, row["directory"].as_str().expect("authored partition directory")))
    }

    /// 💽️ Resolves the authored ledger when every partition already has a published size.
    pub fn for_existing_partitions(capacities: &BTreeMap<String, u64>, cancelled: &dyn Fn() -> bool) -> Result<Self, BudgetError> {
        use BudgetError::Invalid;
        let resolved = Self::project_existing(&POLICY, capacities, cancelled)?;
        static STRICT: LazyLock<JsonValue> = LazyLock::new(|| document(include_str!("../../../🔣️policy.json")));
        let strict = &STRICT["storage"]["strictStorage"];
        let rust = resolved.partitions.get("rust").ok_or(Invalid)?;
        let strict_capacity = field(strict, "capacityBytes");
        let strict_filesystem = field(strict, "filesystemBytes");
        if rust.capacity_bytes != capacities["rust"] || Some(rust.directory.as_str()) != strict["directory"].as_str() ||
            strict_filesystem % 1_048_576 != 0 || strict_filesystem.checked_add(1_048_576).is_none_or(|v| v > strict_capacity) ||
            field(strict, "maximumArtifactBytes") > strict_filesystem || field(strict, "maximumWorkspaceBytes") > strict_filesystem ||
            strict_capacity.checked_sub(strict_filesystem) != rust.capacity_bytes.checked_sub(rust.filesystem_bytes) { return Err(Invalid); }
        Ok(resolved)
    }

    fn project_existing(policy: &JsonValue, capacities: &BTreeMap<String, u64>, cancelled: &dyn Fn() -> bool) -> Result<Self, BudgetError> {
        use BudgetError::Invalid;
        Self::project(policy, cancelled)?;
        let declared = policy["partitions"].as_object().ok_or(Invalid)?;
        if declared.iter().any(|(id, row)| partition_applies(id, std::env::consts::OS) && row["essential"] == true && !capacities.contains_key(id)) || capacities.keys().any(|id| !declared.contains_key(id) || !partition_applies(id, std::env::consts::OS)) { return Err(Invalid); }
        let maximum = field(policy, "maximumBytes");
        let mut total = maximum;
        let mut ledger = policy.clone();
        let mut changed = false;
        for (id, original) in declared.iter() {
            if cancelled() { return Err(BudgetError::Cancelled); }
            if !partition_applies(id, std::env::consts::OS) { continue; }
            let Some(&bytes) = capacities.get(id) else { continue; };
            if bytes < 32 * 1_048_576 || bytes % 1_048_576 != 0 || bytes > 9_007_199_254_740_991 { return Err(Invalid); }
            let before = field(original, "capacityBytes");
            if bytes == before { continue; }
            let filesystem = bytes - 1_048_576;
            let logical = i128::from(field(original, "maximumLogicalBytes")) + i128::from(bytes) - i128::from(before);
            let Ok(logical) = u64::try_from(logical) else { continue; };
            let mut row = original.clone();
            let members = row.as_object_mut().ok_or(Invalid)?;
            members.insert("capacityBytes", bytes.into());
            members.insert("maximumLogicalBytes", logical.min(filesystem).into());
            if let Some(artifact) = original["maximumArtifactBytes"].as_u64() {
                members.insert("maximumArtifactBytes", artifact.min(filesystem).into());
            }
            let mut candidate = policy.clone();
            candidate.as_object_mut().ok_or(Invalid)?.insert("maximumBytes", (maximum - before + bytes).into());
            candidate.get_mut("partitions").and_then(JsonValue::as_object_mut).ok_or(Invalid)?.insert(id, row.clone());
            match Self::project(&candidate, cancelled) {
                Ok(_) => {
                    ledger.get_mut("partitions").and_then(JsonValue::as_object_mut).ok_or(Invalid)?.insert(id, row);
                    total = total - before + bytes;
                    changed = true;
                }
                Err(Invalid) => (),
                Err(error) => return Err(error),
            }
        }
        ledger.as_object_mut().ok_or(Invalid)?.insert("maximumBytes", total.into());
        Self::project(if changed { &ledger } else { policy }, cancelled)
    }

    fn project(value: &JsonValue, cancelled: &dyn Fn() -> bool) -> Result<Self, BudgetError> {
        Self::project_for_platform(value, std::env::consts::OS, cancelled)
    }

    fn project_for_platform(value: &JsonValue, platform: &str, cancelled: &dyn Fn() -> bool) -> Result<Self, BudgetError> {
        use BudgetError::Invalid;
        VALIDATOR.validate_value_observing(value, &Default::default(), cancelled)
            .map_err(|err| if matches!(err, SchemaError::Cancelled) { BudgetError::Cancelled } else { Invalid })?;
        let maximum_bytes = value["maximumBytes"].as_u64().ok_or(Invalid)?;
        let maximum_control_bytes = value["maximumControlBytes"].as_u64().ok_or(Invalid)?;
        let tiny = field(&SCHEMA["$defs"]["filesystemOverhead"]["const"], "tinyCapacityBytes");
        let mut partitions = BTreeMap::new();
        let mut paths = Vec::<String>::new();
        let mut short_paths = Vec::<String>::new();
        let mut partition_bytes = 0u64;
        for (id, row) in value["partitions"].as_object().ok_or(Invalid)?.iter() {
            if cancelled() { return Err(BudgetError::Cancelled); }
            if !partition_applies(id, platform) { continue; }
            let directory = row["directory"].as_str().ok_or(Invalid)?;
            let folded = directory.to_lowercase();
            if directory.split('/').any(|part| matches!(part, "" | "." | "..")) ||
                directory.chars().any(|c| c < ' ' || c == ':' || c == '\\') ||
                !short_rooted(row) && overlap(&folded, ".cache/b/c") ||
                (if short_rooted(row) { &short_paths } else { &paths }).iter().any(|previous| overlap(&folded, previous)) { return Err(Invalid); }
            if short_rooted(row) { short_paths.push(folded); } else { paths.push(folded); }
            let capacity_bytes = row["capacityBytes"].as_u64().ok_or(Invalid)?;
            let maximum_logical_bytes = row["maximumLogicalBytes"].as_u64().ok_or(Invalid)?;
            let unit = 1_048_576;
            if capacity_bytes % unit != 0 { return Err(Invalid); }
            let filesystem_bytes = capacity_bytes.checked_sub(unit).ok_or(Invalid)?;
            let maximum_artifact_bytes = row["maximumArtifactBytes"].as_u64().unwrap_or(filesystem_bytes);
            if maximum_artifact_bytes > filesystem_bytes || capacity_bytes <= tiny && maximum_logical_bytes > filesystem_bytes { return Err(Invalid); }
            partition_bytes = partition_bytes.checked_add(capacity_bytes).ok_or(Invalid)?;
            partitions.insert(id.to_owned(), PartitionBudget { directory: directory.to_owned(), capacity_bytes,
                maximum_logical_bytes, maximum_artifact_bytes, filesystem_bytes });
        }
        let headroom_bytes = maximum_bytes.checked_sub(partition_bytes).and_then(|v| v.checked_sub(maximum_control_bytes)).ok_or(Invalid)?;
        Ok(Self { maximum_bytes, maximum_control_bytes, partition_bytes, headroom_bytes, partitions })
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
