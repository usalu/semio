//! 🪪️ Mutation leaf descriptor: the descriptor record, its validation errors, the descriptor, roster and uniqueness validators and the owner, path and name helpers. See [`super`].

use super::*;

//#region 🧩️ConcatConstSlices
/// 🧩️ Joins `parts` in order into one `N`-element array at compile time (`N` is their summed length), the table a grouped mutation aggregate publishes over its groups' own tables; `fill` only seeds the array before every slot is overwritten.
pub const fn concat_const_slices<T: Copy, const N: usize>(parts: &[&[T]], fill: T) -> [T; N] {
    let mut out = [fill; N];
    let mut at = 0;
    let mut part = 0;
    while part < parts.len() {
        let slice = parts[part];
        let mut index = 0;
        while index < slice.len() {
            out[at] = slice[index];
            at += 1;
            index += 1;
        }
        part += 1;
    }
    assert!(at == N, "concatenated tables must fill the declared length");
    out
}
//#endregion 🧩️ConcatConstSlices

//#region 🪪️MutationLeafDescriptor
/// 🧷️ Exact fourteen-field static metadata contract for one direct mutation leaf.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MutationLeafDescriptor {
    pub schema_version: u32,
    pub owner: &'static str,
    pub semantic_kind: &'static str,
    pub display_name: &'static str,
    pub emoji: &'static str,
    pub aggregate_variant: &'static str,
    pub payload_schema: &'static str,
    pub text_opcode: Option<&'static str>,
    pub binary_tag: Option<u32>,
    pub invertibility: MutationInvertibility,
    pub diff_participation: MutationDiffParticipation,
    pub outcome_classes: &'static [MutationOutcomeClass],
    pub composition: MutationComposition,
    pub required_language_surfaces: &'static [MutationLanguageSurface],
}

/// 🌱️ Hand-written, not derived — same reason as `MutationInvertibility` above. `&'static str`/
/// `&'static [T]` have no blanket `ToValue` (unlike `String`/`Vec<T>`), so string/slice fields are
/// encoded inline rather than through a generic impl.
impl semio_framework_value::ToValue for MutationLeafDescriptor {
    fn to_value(&self) -> semio_framework_value::DslValue {
        let entries = vec![
            ("schemaVersion".to_string(), semio_framework_value::ToValue::to_value(&self.schema_version)),
            ("owner".to_string(), semio_framework_value::DslValue::String(self.owner.to_string())),
            ("semanticKind".to_string(), semio_framework_value::DslValue::String(self.semantic_kind.to_string())),
            ("displayName".to_string(), semio_framework_value::DslValue::String(self.display_name.to_string())),
            ("emoji".to_string(), semio_framework_value::DslValue::String(self.emoji.to_string())),
            ("aggregateVariant".to_string(), semio_framework_value::DslValue::String(self.aggregate_variant.to_string())),
            ("payloadSchema".to_string(), semio_framework_value::DslValue::String(self.payload_schema.to_string())),
            ("textOpcode".to_string(), match self.text_opcode { Some(s) => semio_framework_value::DslValue::String(s.to_string()), None => semio_framework_value::DslValue::Null }),
            ("binaryTag".to_string(), semio_framework_value::ToValue::to_value(&self.binary_tag)),
            ("invertibility".to_string(), semio_framework_value::ToValue::to_value(&self.invertibility)),
            ("diffParticipation".to_string(), semio_framework_value::ToValue::to_value(&self.diff_participation)),
            ("outcomeClasses".to_string(), semio_framework_value::DslValue::Array(self.outcome_classes.iter().map(semio_framework_value::ToValue::to_value).collect())),
            ("composition".to_string(), semio_framework_value::ToValue::to_value(&self.composition)),
            ("requiredLanguageSurfaces".to_string(), semio_framework_value::DslValue::Array(self.required_language_surfaces.iter().map(semio_framework_value::ToValue::to_value).collect())),
        ];
        semio_framework_value::DslValue::object(entries)
    }
}

/// ❌️ Identifies a static descriptor field that violates the language-neutral schema contract.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MutationLeafDescriptorValidationError {
    pub field: &'static str,
    pub requirement: &'static str,
}

/// 📍️ Identifies a same-owner static roster violation and its duplicate positions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MutationLeafDescriptorRosterValidationError {
    pub owner: &'static str,
    pub field: &'static str,
    pub first_index: usize,
    pub index: usize,
}

impl MutationLeafDescriptor {
    /// ✅️ Validates this exact static descriptor against the fourteen-field schema contract.
    pub const fn validate(&self) -> Result<(), MutationLeafDescriptorValidationError> {
        validate_mutation_leaf_descriptor(self)
    }
}

/// 🌿️ Validates one static descriptor without introducing defaults or partial metadata.
pub const fn validate_mutation_leaf_descriptor(descriptor: &MutationLeafDescriptor) -> Result<(), MutationLeafDescriptorValidationError> {
    if descriptor.schema_version != 1 {
        return Err(MutationLeafDescriptorValidationError { field: "schemaVersion", requirement: "must equal 1" });
    }
    if !mutation_leaf_descriptor_owner(descriptor.owner) {
        return Err(MutationLeafDescriptorValidationError { field: "owner", requirement: "must name a non-compose direct mutation leaf" });
    }
    if !mutation_leaf_descriptor_kebab(descriptor.semantic_kind) {
        return Err(MutationLeafDescriptorValidationError { field: "semanticKind", requirement: "must be a two-or-more-segment kebab identifier" });
    }
    if descriptor.display_name.is_empty() {
        return Err(MutationLeafDescriptorValidationError { field: "displayName", requirement: "must be non-empty" });
    }
    if descriptor.emoji.is_empty() {
        return Err(MutationLeafDescriptorValidationError { field: "emoji", requirement: "must be non-empty" });
    }
    if !mutation_leaf_descriptor_pascal(descriptor.aggregate_variant) {
        return Err(MutationLeafDescriptorValidationError { field: "aggregateVariant", requirement: "must be an ASCII Pascal identifier" });
    }
    if descriptor.payload_schema.is_empty() {
        return Err(MutationLeafDescriptorValidationError { field: "payloadSchema", requirement: "must be non-empty" });
    }
    if let Some(opcode) = descriptor.text_opcode {
        if !mutation_leaf_descriptor_kebab(opcode) {
            return Err(MutationLeafDescriptorValidationError { field: "textOpcode", requirement: "must be null or a two-or-more-segment kebab identifier" });
        }
    }
    if descriptor.outcome_classes.is_empty() || !mutation_leaf_descriptor_outcomes_unique(descriptor.outcome_classes) {
        return Err(MutationLeafDescriptorValidationError { field: "outcomeClasses", requirement: "must be a non-empty unique array" });
    }
    if descriptor.required_language_surfaces.is_empty() || !mutation_leaf_descriptor_surfaces_unique(descriptor.required_language_surfaces) || !mutation_leaf_descriptor_has_rust(descriptor.required_language_surfaces) {
        return Err(MutationLeafDescriptorValidationError { field: "requiredLanguageSurfaces", requirement: "must be a non-empty unique array containing rust" });
    }
    Ok(())
}

/// 🔍️ Validates exact descriptor uniqueness within one explicit owner roster.
pub const fn validate_mutation_leaf_descriptor_roster(mutation_root: &'static str, descriptors: &'static [MutationLeafDescriptor], owner_layout: MutationOwnerLayout) -> Result<(), MutationLeafDescriptorRosterValidationError> {
    if !mutation_leaf_descriptor_root(mutation_root) {
        return Err(MutationLeafDescriptorRosterValidationError { owner: mutation_root, field: "owner", first_index: 0, index: 0 });
    }
    if let MutationOwnerLayout::DomainOperations(owners) = owner_layout {
        if owners.is_empty() || owners.len() != descriptors.len() {
            return Err(MutationLeafDescriptorRosterValidationError { owner: mutation_root, field: "owner", first_index: 0, index: 0 });
        }
    }
    let layout_valid = mutation_owner_layout_valid(mutation_root, owner_layout);
    let mut index = 0;
    while index < descriptors.len() {
        let descriptor = &descriptors[index];
        if let Err(error) = validate_mutation_leaf_descriptor(descriptor) {
            return Err(MutationLeafDescriptorRosterValidationError { owner: mutation_root, field: error.field, first_index: index, index });
        }
        if !layout_valid || !mutation_owner_layout_identity_matches(mutation_root, owner_layout, descriptor.owner, descriptor.semantic_kind) {
            return Err(MutationLeafDescriptorRosterValidationError { owner: mutation_root, field: "owner", first_index: index, index });
        }
        index += 1;
    }
    validate_mutation_leaf_descriptor_roster_uniqueness(mutation_root, descriptors, owner_layout)
}

/// 🧮️ Checks cross-leaf uniqueness and roster completeness after individual leaf source validation, one hashed pass per identity field (linear in the roster, each key hashed over at most its last 48 bytes so evaluation stays far below the const-eval step budget).
pub const fn validate_mutation_leaf_descriptor_roster_uniqueness(mutation_root: &'static str, descriptors: &'static [MutationLeafDescriptor], owner_layout: MutationOwnerLayout) -> Result<(), MutationLeafDescriptorRosterValidationError> {
    if let MutationOwnerLayout::DomainOperations(owners) = owner_layout {
        if owners.is_empty() || owners.len() != descriptors.len() {
            return Err(MutationLeafDescriptorRosterValidationError { owner: mutation_root, field: "owner", first_index: 0, index: 0 });
        }
    }
    let fields = ["semanticKind", "owner", "textOpcode", "binaryTag"];
    let mut field = 0;
    while field < 4 {
        let duplicate = if descriptors.len() <= 512 {
            first_duplicate::<1024>(descriptors, field as u8)
        } else if descriptors.len() <= 2048 {
            first_duplicate::<4096>(descriptors, field as u8)
        } else {
            first_duplicate::<65536>(descriptors, field as u8)
        };
        if let Some((first, second)) = duplicate {
            return Err(MutationLeafDescriptorRosterValidationError { owner: mutation_root, field: fields[field], first_index: first, index: second });
        }
        field += 1;
    }
    Ok(())
}

const fn identity_key(descriptor: &MutationLeafDescriptor, field: u8) -> Option<&'static str> {
    match field {
        0 => Some(descriptor.semantic_kind),
        1 => Some(descriptor.owner),
        _ => descriptor.text_opcode,
    }
}

const IDENTITY_HASH_TAIL_BYTES: usize = 32;

const IDENTITY_HASH_HEAD_BYTES: usize = 16;

const IDENTITY_HASH_STRIDE_SAMPLES: usize = 32;

pub(super) const fn identity_hash(descriptor: &MutationLeafDescriptor, field: u8) -> Option<u32> {
    if field == 3 {
        return match descriptor.binary_tag {
            Some(tag) => Some(tag.wrapping_mul(2654435761)),
            None => None,
        };
    }
    let Some(key) = identity_key(descriptor, field) else { return None };
    let bytes = key.as_bytes();
    let mut hash = (2166136261u32 ^ bytes.len() as u32).wrapping_mul(16777619);
    let stride = bytes.len() / IDENTITY_HASH_STRIDE_SAMPLES + 1;
    let mut index = 0;
    while index < bytes.len() {
        hash = (hash ^ bytes[index] as u32).wrapping_mul(16777619);
        index += stride;
    }
    index = 0;
    while index < bytes.len() && index < IDENTITY_HASH_HEAD_BYTES {
        hash = (hash ^ bytes[index] as u32).wrapping_mul(16777619);
        index += 1;
    }
    index = if bytes.len() > IDENTITY_HASH_TAIL_BYTES { bytes.len() - IDENTITY_HASH_TAIL_BYTES } else { 0 };
    while index < bytes.len() {
        hash = (hash ^ bytes[index] as u32).wrapping_mul(16777619);
        index += 1;
    }
    Some(hash)
}

const fn same_identity(left: &MutationLeafDescriptor, right: &MutationLeafDescriptor, field: u8) -> bool {
    if field == 3 {
        return match (left.binary_tag, right.binary_tag) {
            (Some(a), Some(b)) => a == b,
            _ => false,
        };
    }
    match (identity_key(left, field), identity_key(right, field)) {
        (Some(a), Some(b)) => mutation_leaf_descriptor_str_eq(a, b),
        _ => false,
    }
}

const fn first_duplicate<const SLOTS: usize>(descriptors: &'static [MutationLeafDescriptor], field: u8) -> Option<(usize, usize)> {
    if descriptors.len() >= SLOTS { panic!("mutation leaf descriptor roster exceeds the uniqueness table"); }
    let mut table = [0u32; SLOTS];
    let mut index = 0;
    while index < descriptors.len() {
        if let Some(hash) = identity_hash(&descriptors[index], field) {
            let mut slot = (hash as usize) % SLOTS;
            loop {
                let held = table[slot];
                if held == 0 {
                    table[slot] = index as u32 + 1;
                    break;
                }
                let other = held as usize - 1;
                if same_identity(&descriptors[other], &descriptors[index], field) {
                    return Some((other, index));
                }
                slot = (slot + 1) % SLOTS;
            }
        }
        index += 1;
    }
    None
}

const MUTATION_ROOT_MARKER: &[u8] = "/🧬️mutations/".as_bytes();

const MUTATION_ROOT_SUFFIX: &[u8] = "/🧬️mutations".as_bytes();

const fn mutation_leaf_descriptor_owner(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.is_empty() { return false; }
    let mut index = 0;
    let mut marker = false;
    while index < bytes.len() {
        if bytes[index] == b'\n' || bytes[index] == b'\r' || (index + 2 < bytes.len() && bytes[index] == 0xe2 && bytes[index + 1] == 0x80 && (bytes[index + 2] == 0xa8 || bytes[index + 2] == 0xa9)) { return false; }
        if (index == 0 || bytes[index - 1] == b'/') && mutation_leaf_descriptor_bytes_at(bytes, index, b"compose") && (index + 7 == bytes.len() || bytes[index + 7] == b'/') { return false; }
        if !marker && index > 0 && index + MUTATION_ROOT_MARKER.len() < bytes.len() && mutation_leaf_descriptor_bytes_at(bytes, index, MUTATION_ROOT_MARKER) { marker = true; }
        index += 1;
    }
    marker
}

pub(super) const fn mutation_leaf_descriptor_root(value: &str) -> bool {
    let bytes = value.as_bytes();
    mutation_leaf_descriptor_relative_path(bytes) && mutation_leaf_descriptor_path_safe(bytes) && bytes.len() > MUTATION_ROOT_SUFFIX.len() && mutation_leaf_descriptor_bytes_at(bytes, bytes.len() - MUTATION_ROOT_SUFFIX.len(), MUTATION_ROOT_SUFFIX)
}

const fn mutation_leaf_descriptor_direct_child(root: &str, owner: &str) -> bool {
    let root = root.as_bytes();
    let owner = owner.as_bytes();
    if owner.len() <= root.len() + 1 || !mutation_leaf_descriptor_bytes_at(owner, 0, root) || owner[root.len()] != b'/' { return false; }
    let start = root.len() + 1;
    let mut index = start;
    while index < owner.len() {
        if owner[index] == b'/' || owner[index] == b'\\' || owner[index] == 0 { return false; }
        index += 1;
    }
    !(owner.len() == start + 1 && owner[start] == b'.') && !(owner.len() == start + 2 && owner[start] == b'.' && owner[start + 1] == b'.')
}

const fn mutation_owner_domain_child(root: &str, owner: &str) -> bool {
    if !mutation_leaf_source_path(owner) { return false; }
    let root = root.as_bytes();
    let owner = owner.as_bytes();
    if owner.len() <= root.len() + 1 || !mutation_leaf_descriptor_bytes_at(owner, 0, root) || owner[root.len()] != b'/' { return false; }
    let mut index = root.len() + 1;
    let mut separators = 0;
    while index < owner.len() {
        if owner[index] == b'/' { separators += 1; }
        index += 1;
    }
    separators == 1
}

pub(super) const fn mutation_owner_layout_valid(root: &str, layout: MutationOwnerLayout) -> bool {
    if let MutationOwnerLayout::DomainOperations(owners) = layout {
        let mut index = 0;
        while index < owners.len() {
            let entry = &owners[index];
            if !mutation_owner_domain_child(root, entry.owner) || !mutation_leaf_descriptor_kebab(entry.semantic_kind) { return false; }
            index += 1;
        }
    }
    true
}

pub(super) const fn mutation_owner_layout_identity_matches(root: &str, layout: MutationOwnerLayout, owner: &str, semantic_kind: &str) -> bool {
    match layout {
        MutationOwnerLayout::Flat => mutation_leaf_descriptor_direct_child(root, owner),
        MutationOwnerLayout::DomainOperations(owners) => {
            if !mutation_owner_domain_child(root, owner) { return false; }
            let mut index = 0;
            let mut matches = 0;
            while index < owners.len() {
                let entry = &owners[index];
                let same_owner = mutation_leaf_descriptor_str_eq(owner, entry.owner);
                let same_identity = mutation_leaf_descriptor_str_eq(semantic_kind, entry.semantic_kind);
                if same_owner != same_identity { return false; }
                if same_owner { matches += 1; }
                index += 1;
            }
            matches == 1
        }
    }
}

pub(super) const fn mutation_leaf_descriptor_relative_path(bytes: &[u8]) -> bool {
    if bytes.is_empty() || bytes[0] == b'/' || bytes[0] == b'\\' { return false; }
    let mut start = 0;
    let mut index = 0;
    while index <= bytes.len() {
        if index == bytes.len() || bytes[index] == b'/' {
            let length = index - start;
            if length == 0 || (length == 1 && bytes[start] == b'.') || (length == 2 && bytes[start] == b'.' && bytes[start + 1] == b'.') { return false; }
            start = index + 1;
        } else if bytes[index] == b'\\' || bytes[index] == b':' || bytes[index] == 0 { return false; }
        index += 1;
    }
    true
}

pub(super) const fn mutation_leaf_descriptor_path_safe(bytes: &[u8]) -> bool {
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'\n' || bytes[index] == b'\r' || (index + 2 < bytes.len() && bytes[index] == 0xe2 && bytes[index + 1] == 0x80 && (bytes[index + 2] == 0xa8 || bytes[index + 2] == 0xa9)) { return false; }
        if (index == 0 || bytes[index - 1] == b'/') && mutation_leaf_descriptor_bytes_at(bytes, index, b"compose") && (index + 7 == bytes.len() || bytes[index + 7] == b'/') { return false; }
        index += 1;
    }
    true
}

const fn mutation_leaf_descriptor_kebab(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() < 3 || !mutation_leaf_descriptor_ascii_lower(bytes[0]) { return false; }
    let mut index = 1;
    let mut hyphen = false;
    while index < bytes.len() {
        let byte = bytes[index];
        if byte == b'-' {
            if index + 1 == bytes.len() || bytes[index + 1] == b'-' { return false; }
            hyphen = true;
        } else if !mutation_leaf_descriptor_ascii_lower(byte) && !mutation_leaf_descriptor_ascii_digit(byte) { return false; }
        index += 1;
    }
    hyphen
}

const fn mutation_leaf_descriptor_pascal(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.is_empty() || !mutation_leaf_descriptor_ascii_upper(bytes[0]) { return false; }
    let mut index = 1;
    while index < bytes.len() {
        let byte = bytes[index];
        if !mutation_leaf_descriptor_ascii_upper(byte) && !mutation_leaf_descriptor_ascii_lower(byte) && !mutation_leaf_descriptor_ascii_digit(byte) { return false; }
        index += 1;
    }
    true
}

const fn mutation_leaf_descriptor_outcomes_unique(values: &[MutationOutcomeClass]) -> bool {
    let mut index = 0;
    while index < values.len() {
        let mut duplicate = index + 1;
        while duplicate < values.len() {
            if values[index] as u8 == values[duplicate] as u8 { return false; }
            duplicate += 1;
        }
        index += 1;
    }
    true
}

const fn mutation_leaf_descriptor_surfaces_unique(values: &[MutationLanguageSurface]) -> bool {
    let mut index = 0;
    while index < values.len() {
        let mut duplicate = index + 1;
        while duplicate < values.len() {
            if values[index] as u8 == values[duplicate] as u8 { return false; }
            duplicate += 1;
        }
        index += 1;
    }
    true
}

const fn mutation_leaf_descriptor_has_rust(values: &[MutationLanguageSurface]) -> bool {
    let mut index = 0;
    while index < values.len() {
        if values[index] as u8 == MutationLanguageSurface::Rust as u8 { return true; }
        index += 1;
    }
    false
}

pub(super) const fn mutation_leaf_descriptor_bytes_at(bytes: &[u8], index: usize, needle: &[u8]) -> bool {
    if index + needle.len() > bytes.len() { return false; }
    let mut offset = 0;
    while offset < needle.len() {
        if bytes[index + offset] != needle[offset] { return false; }
        offset += 1;
    }
    true
}

pub(super) const fn mutation_leaf_descriptor_str_eq(left: &str, right: &str) -> bool {
    let left = left.as_bytes();
    let right = right.as_bytes();
    if left.len() != right.len() { return false; }
    let mut index = left.len();
    while index > 0 {
        index -= 1;
        if left[index] != right[index] { return false; }
    }
    true
}

const fn mutation_leaf_descriptor_ascii_lower(byte: u8) -> bool { byte >= b'a' && byte <= b'z' }

const fn mutation_leaf_descriptor_ascii_upper(byte: u8) -> bool { byte >= b'A' && byte <= b'Z' }

const fn mutation_leaf_descriptor_ascii_digit(byte: u8) -> bool { byte >= b'0' && byte <= b'9' }
//#endregion 🪪️MutationLeafDescriptor
