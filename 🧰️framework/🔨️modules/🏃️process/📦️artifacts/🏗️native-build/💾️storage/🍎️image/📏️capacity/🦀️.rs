//! 📏️ Bounds usable payload on a fixed native image after metadata and journal reservations.

use semio_framework_schema_validator::{parse_bounded_buffer, JsonBufferBounds};
use std::sync::LazyLock;

struct Capacity {
    minimum: u64,
    initial: u64,
    container: u64,
    metadata: u64,
    threshold: u64,
    extra: u64,
    divisor: u64,
    journal: u64,
}

static MODEL: LazyLock<Capacity> = LazyLock::new(|| {
    let document = |source: &str| parse_bounded_buffer(source, JsonBufferBounds::for_bytes(source.len()), &|| false).expect("image capacity schema");
    let field = |value: &semio_framework_schema_validator::JsonValue, key: &str| value[key].as_u64().expect("authored capacity integer");
    let image = document(include_str!("../../🧬️schema/🔣️.json"));
    let sparse = document(include_str!("../🪶️sparse/🧬️schema/🔣️.json"));
    let capacity = document(include_str!("🧬️schema/🔣️.json"));
    let image = &image["definitions"]["ImageProtocol"]["const"];
    let protocol = &capacity["definitions"]["Protocol"]["const"];
    Capacity {
        minimum: field(image, "minimumFilesystemBytes"),
        initial: field(&sparse["definitions"]["Protocol"]["const"], "initialBytes"),
        container: field(protocol, "containerFixedBytes"),
        metadata: field(protocol, "metadataFixedBytes"),
        threshold: field(protocol, "metadataLargeThresholdBytes"),
        extra: field(protocol, "metadataLargeExtraBytes"),
        divisor: field(protocol, "metadataDivisor"),
        journal: field(image, "journalMaximumBytes") + field(image, "journalCheckpointBytes"),
    }
});

pub(super) fn usable(bytes: u64) -> Option<u64> {
    let model = &*MODEL;
    if bytes < model.minimum { return None; }
    let volume = if bytes <= model.initial { bytes.checked_sub(model.container)? } else { bytes };
    let extra = if volume > model.threshold { model.extra } else { 0 };
    volume.checked_sub(model.metadata + extra + volume.div_ceil(model.divisor) + model.journal)
}

#[cfg(test)]
mod tests {
    #[test]
    fn published_capacity_vectors() {
        let corpus: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
        for row in corpus["usable"].as_array().unwrap() {
            assert_eq!(super::usable(row["imageBytes"].as_u64().unwrap()), row["usableBytes"].as_u64());
        }
        assert_eq!(super::usable(1024), None);
    }
}
