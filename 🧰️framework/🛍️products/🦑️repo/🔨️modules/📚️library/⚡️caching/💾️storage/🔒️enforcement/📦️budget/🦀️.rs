//! 📏️ Resolves the repository storage ledger from its authored partition policy.

use semio_framework_schema_validator::{parse_bounded_buffer, JsonBufferBounds, JsonValue, OwnedJsonSchemaValidator, SchemaError};
use std::collections::BTreeMap;
use std::sync::LazyLock;

#[path = "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/📏️capacity/🦀️.rs"]
mod capacity;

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
    pub usable_bytes: u64,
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

impl RepositoryBudget {
    /// 🔒️ The partitions the authored policy marks `essential`: every read needs their published image, and a partition without the mark keeps its authored capacity when its image is missing.
    pub fn essential_images() -> impl Iterator<Item = &'static str> {
        POLICY["partitions"].as_object().expect("authored cache partitions").iter().filter(|(_, row)| row["essential"] == true).map(|(id, _)| id)
    }

    /// 📖️ Reads a bounded policy, preserving the physical capacity of existing oversized images.
    pub fn read(source: &str, existing: bool, cancelled: &dyn Fn() -> bool) -> Result<Self, BudgetError> {
        if cancelled() { return Err(BudgetError::Cancelled); }
        let value = parse_bounded_buffer(source, JsonBufferBounds::for_bytes(262144), cancelled)
            .map_err(|_| if cancelled() { BudgetError::Cancelled } else { BudgetError::Invalid })?;
        Self::project(&value, existing, cancelled)
    }

    /// 🗺️ Enumerates the authored checkout-relative directories used to observe existing image receipts.
    pub fn image_directories() -> impl Iterator<Item = (&'static str, &'static str)> {
        POLICY["partitions"].as_object().expect("authored cache partitions").iter()
            .map(|(id, row)| (id, row["directory"].as_str().expect("authored partition directory")))
    }

    /// 💽️ Resolves the authored ledger when every partition already has a published size.
    pub fn for_existing_images(capacities: &BTreeMap<String, u64>, cancelled: &dyn Fn() -> bool) -> Result<Self, BudgetError> {
        use BudgetError::Invalid;
        let policy = &*POLICY;
        let declared = policy["partitions"].as_object().ok_or(Invalid)?;
        if capacities.len() > declared.len() || Self::essential_images().any(|id| !capacities.contains_key(id)) || capacities.keys().any(|id| !declared.contains_key(id)) { return Err(Invalid); }
        let maximum = field(policy, "maximumBytes");
        let mut total = maximum;
        let mut ledger = policy.clone();
        for (id, original) in declared.iter() {
            if cancelled() { return Err(BudgetError::Cancelled); }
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
            match Self::project(&candidate, true, cancelled) {
                Ok(_) => {
                    ledger.get_mut("partitions").and_then(JsonValue::as_object_mut).ok_or(Invalid)?.insert(id, row);
                    total = total - before + bytes;
                }
                Err(Invalid) => (),
                Err(error) => return Err(error),
            }
        }
        ledger.as_object_mut().ok_or(Invalid)?.insert("maximumBytes", total.into());
        let resolved = Self::project(if total == maximum { policy } else { &ledger }, true, cancelled)?;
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

    fn project(value: &JsonValue, existing: bool, cancelled: &dyn Fn() -> bool) -> Result<Self, BudgetError> {
        use BudgetError::Invalid;
        let mut adjusted;
        let input = if existing {
            adjusted = value.clone();
            let cap = field(&SCHEMA["$defs"]["imageCap"]["const"], "maximumImageBytes");
            let partitions = adjusted.get_mut("partitions").and_then(JsonValue::as_object_mut).ok_or(Invalid)?;
            for (_, row) in partitions.iter_mut() {
                if row["imageShards"]["enabled"].as_bool() != Some(true) && row["capacityBytes"].as_u64().is_some_and(|bytes| bytes > cap) {
                    row.as_object_mut().ok_or(Invalid)?.insert("capacityBytes", cap.into());
                }
            }
            &adjusted
        } else { value };
        VALIDATOR.validate_value_observing(input, &Default::default(), cancelled)
            .map_err(|err| if matches!(err, SchemaError::Cancelled) { BudgetError::Cancelled } else { Invalid })?;
        let maximum_bytes = value["maximumBytes"].as_u64().ok_or(Invalid)?;
        let maximum_control_bytes = value["maximumControlBytes"].as_u64().ok_or(Invalid)?;
        let tiny = field(&SCHEMA["$defs"]["filesystemOverhead"]["const"], "tinyCapacityBytes");
        let mut partitions = BTreeMap::new();
        let mut paths = Vec::<String>::new();
        let mut partition_bytes = 0u64;
        for (id, row) in value["partitions"].as_object().ok_or(Invalid)?.iter() {
            if cancelled() { return Err(BudgetError::Cancelled); }
            let directory = row["directory"].as_str().ok_or(Invalid)?;
            let folded = directory.to_lowercase();
            if directory.split('/').any(|part| matches!(part, "" | "." | "..")) ||
                directory.chars().any(|c| c < ' ' || c == ':' || c == '\\') ||
                overlap(&folded, ".cache/b/c") || paths.iter().any(|previous| overlap(&folded, previous)) { return Err(Invalid); }
            paths.push(folded);
            let capacity_bytes = row["capacityBytes"].as_u64().ok_or(Invalid)?;
            let maximum_logical_bytes = row["maximumLogicalBytes"].as_u64().ok_or(Invalid)?;
            let unit = 1_048_576;
            if capacity_bytes % unit != 0 { return Err(Invalid); }
            let filesystem_bytes = capacity_bytes.checked_sub(unit).ok_or(Invalid)?;
            let usable_bytes = capacity::usable(filesystem_bytes).ok_or(Invalid)?;
            let maximum_artifact_bytes = row["maximumArtifactBytes"].as_u64().unwrap_or(filesystem_bytes);
            if maximum_artifact_bytes > filesystem_bytes || capacity_bytes <= tiny && maximum_logical_bytes > usable_bytes { return Err(Invalid); }
            partition_bytes = partition_bytes.checked_add(capacity_bytes).ok_or(Invalid)?;
            partitions.insert(id.to_owned(), PartitionBudget { directory: directory.to_owned(), capacity_bytes,
                maximum_logical_bytes, maximum_artifact_bytes, filesystem_bytes, usable_bytes });
        }
        let headroom_bytes = maximum_bytes.checked_sub(partition_bytes).and_then(|v| v.checked_sub(maximum_control_bytes)).ok_or(Invalid)?;
        Ok(Self { maximum_bytes, maximum_control_bytes, partition_bytes, headroom_bytes, partitions })
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
