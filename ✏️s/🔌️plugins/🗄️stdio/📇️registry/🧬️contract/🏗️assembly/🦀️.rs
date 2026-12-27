//! 🏗️ Assembly of stdio artifact contributions: schema definitions, executable declarations, native codec receipts, capability ledgers and the validated contribution registry.

use semio_os_kernel as kernel;
use semio_plugin::io::FormatDescriptor;
use semio_plugin::{
    ArtifactCapability, ArtifactCapabilityKind, ArtifactDeclaration, ArtifactDefinition, ArtifactDefinitionError, ArtifactExecutableIdentity, ArtifactIdentity, ArtifactIdentityClaim, ArtifactIdentityNamespace, ArtifactKindSpec, ArtifactLocale,
    PluginAssemblyError,
};
use semio_framework_value_derive as value_derive;
use std::collections::{BTreeMap, BTreeSet};

#[path = "../🪜️definition-hierarchy/🦀️.rs"]
pub mod definition_hierarchy;
use definition_hierarchy::StdioArtifactDefinition;

#[path = "../../🦀️.rs"]
pub mod registry;

/// 📚️ The `s.stdio.registry` shared schema documents: contracts several stdio artifacts `$ref` that no single artifact
/// owns — `$defs/SnapshotPatch` of every `patch-snapshot` leaf. Every package that runs those artifacts' editors declares
/// them (`PluginBuilder::schema_documents`: `stdio` itself and its `stdio-image`/`stdio-media` hosts), so the runtime
/// input reader (`registered_input_schema_document`) resolves them.
pub const STDIO_REGISTRY_SCHEMA_DOCUMENTS: semio_framework_schema_registry::ScopeSchemaExports = semio_framework_schema_registry::ScopeSchemaExports {
    scope: "s.stdio.registry",
    exports: &[semio_framework_schema_registry::SchemaExport { id: "schema", leaves: semio_framework_schema_registry::FacetLeaves { rust: "", typescript: "", graphql: "", json_schema: include_str!("../../🧬️schema/🔣️.json"), proto: "" } }],
};

/// 🧩 One schema definition paired with its optional executable declaration.
pub enum ArtifactAssembly {
    Definition(ArtifactDefinition),
    Runtime(Box<ArtifactDeclaration>),
}

impl ArtifactAssembly {
    /// 🧾 Borrows the schema definition represented by this assembly.
    pub fn definition(&self) -> &ArtifactDefinition {
        match self {
            Self::Definition(definition) => definition,
            Self::Runtime(declaration) => declaration.definition(),
        }
    }

    /// 🏠 Takes the executable declaration of a runtime assembly, for the host that runs it.
    pub fn into_runtime(self) -> Result<ArtifactDeclaration, PluginAssemblyError> {
        match self {
            Self::Runtime(declaration) => Ok(*declaration),
            Self::Definition(definition) => Err(failure(format!("{} is a definition-only artifact with no runtime to host", definition.identity()))),
        }
    }
}

/// ⚙️ One schema capability bound to its explicit executable id.
pub struct ArtifactExecutable {
    pub identity: String,
    pub executable: ArtifactExecutableIdentity,
}

impl ArtifactExecutable {
    /// 🧷 Binds the schema capability to the executable of the same explicit id.
    pub fn named(identity: impl Into<String>) -> Self {
        let identity = identity.into();
        Self { executable: ArtifactExecutableIdentity::named(&identity), identity }
    }
}

/// 🏭 One artifact-owned native document codec constructor.
#[derive(Clone, Copy)]
pub struct NativeCodecFactory {
    pub id: &'static str,
    pub artifact: &'static str,
    pub kind: fn() -> ArtifactKindSpec,
    pub codec: fn() -> kernel::os_store::serialization::ArtifactCodec,
}

/// 🪢 One verified native codec factory bound to schema and component identities.
#[derive(Clone)]
pub struct NativeCodecFactoryReceipt {
    pub plugin_id: &'static str,
    pub package_id: String,
    pub package_version: &'static str,
    pub factory_id: String,
    pub descriptor_codec_id: String,
    pub runtime_capability_id: String,
    pub artifact_kind: String,
    pub schema: String,
    pub pack_schema_hash: [u8; 32],
    /// 🔑 Codec key (`ArtifactDsl::EXTENSION`), never a file-name extension.
    pub extension: String,
    pub factory: fn() -> kernel::os_store::serialization::ArtifactCodec,
}

impl NativeCodecFactoryReceipt {
    /// 🔐 Rechecks the immutable factory result before a loader can bind it.
    pub fn instantiate(&self) -> Result<kernel::os_store::serialization::ArtifactCodec, PluginAssemblyError> {
        let codec = (self.factory)();
        if self.plugin_id.is_empty()
            || self.package_id.is_empty()
            || self.package_version.is_empty()
            || codec.schema != self.schema
            || codec.extension != self.extension
            || codec.pack_schema_hash != self.pack_schema_hash
            || codec.pack_schema_hash == [0; 32]
        {
            return Err(failure(format!("native codec receipt {} failed factory verification", self.artifact_kind)));
        }
        Ok(codec)
    }
}

/// 📦 Artifact-owned functions consumed by a selected component catalog.
#[derive(Clone, Copy)]
pub struct ArtifactContribution {
    pub identity: &'static str,
    pub schema: &'static str,
    pub definition_constraint: Option<&'static str>,
    pub definition: fn() -> Result<ArtifactDefinition, PluginAssemblyError>,
    pub assembly: fn() -> Result<ArtifactAssembly, PluginAssemblyError>,
    pub formats: fn() -> Result<Vec<FormatDescriptor>, ArtifactDefinitionError>,
    pub native_codecs: fn() -> Vec<NativeCodecFactory>,
}

/// 🛂 Validates an explicitly authored owner constraint without artifact-specific branches.
pub fn validate_definition_constraint(schema: &str, constraint: &str) -> Result<(), PluginAssemblyError> {
    let validator = semio_framework_schema::OwnedJsonSchemaValidator::compile(constraint).map_err(|error| failure(format!("invalid owned definition constraint: {error}")))?;
    validator.validate_json(schema).map_err(|error| failure(format!("owned definition constraint refused contribution: {error}")))?;
    Ok(())
}

/// 📊 Category counts keep declaration, registration, implementation, and verification distinct.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CapabilityCounts {
    pub codecs: usize,
    pub mutations: usize,
    pub inferences: usize,
}

/// 📒 Honest capability status ledger for one or more artifact schemas.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CapabilityLedger {
    pub declared: CapabilityCounts,
    pub registered: CapabilityCounts,
    pub implemented: CapabilityCounts,
    pub verified: CapabilityCounts,
}

impl CapabilityLedger {
    /// ➕ Adds an independently validated artifact ledger.
    pub fn include(&mut self, other: Self) {
        self.declared.codecs += other.declared.codecs;
        self.declared.mutations += other.declared.mutations;
        self.declared.inferences += other.declared.inferences;
        self.registered.codecs += other.registered.codecs;
        self.registered.mutations += other.registered.mutations;
        self.registered.inferences += other.registered.inferences;
        self.implemented.codecs += other.implemented.codecs;
        self.implemented.mutations += other.implemented.mutations;
        self.implemented.inferences += other.implemented.inferences;
        self.verified.codecs += other.verified.codecs;
        self.verified.mutations += other.verified.mutations;
        self.verified.inferences += other.verified.inferences;
    }
}

/// 🗂 Catalog metadata exposed without leaking the private artifact schema representation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArtifactSchemaSummary {
    pub identity: String,
    pub artifact: String,
    pub directory: String,
    pub dependencies: Vec<String>,
    pub representations: Vec<ArtifactRepresentationClaims>,
    pub source_dialects: Vec<String>,
    pub runtime_capabilities: Vec<String>,
    pub formats: Vec<FormatDescriptor>,
}

/// 🏷️ Raw MIME and extension ownership retained for catalog-wide collision checks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArtifactRepresentationClaims {
    pub mimes: Vec<String>,
    pub extensions: Vec<String>,
}

#[derive(Clone, value_derive::FromValue, value_derive::ToValue)]
#[value(deny_unknown_fields)]
struct Source {
    definition_version: u8,
    id: String,
    artifact: String,
    directory: String,
    dependencies: Vec<String>,
    standards: Vec<Standard>,
    profiles: Vec<Profile>,
    source_dialects: Vec<Dialect>,
    representations: Vec<Representation>,
    codecs: Vec<Codec>,
    mutations: Vec<ExecutableLeaf>,
    inferences: Vec<ExecutableLeaf>,
    resources: Vec<Resource>,
    localized_descriptors: Vec<Localized>,
    conformance_suites: Vec<Conformance>,
    runtime_capabilities: Vec<RuntimeCapability>,
    support_ledger: Ledger,
}

#[derive(Clone, value_derive::FromValue, value_derive::ToValue)]
#[value(deny_unknown_fields)]
struct Standard {
    id: String,
    revision: String,
    normative_source: Option<String>,
    publication_date: Option<String>,
    source_checksum: Option<String>,
    redistribution_status: String,
    clauses_or_features: Vec<String>,
    status: String,
}

#[derive(Clone, value_derive::FromValue, value_derive::ToValue)]
#[value(deny_unknown_fields)]
struct Profile {
    id: String,
    standard: String,
    profile: String,
    status: String,
}

#[derive(Clone, value_derive::FromValue, value_derive::ToValue)]
#[value(deny_unknown_fields)]
struct Dialect {
    id: String,
    standard: String,
    dialect: String,
    registered_code_points: Vec<String>,
    status: String,
}

#[derive(Clone, value_derive::FromValue, value_derive::ToValue)]
#[value(deny_unknown_fields)]
struct Representation {
    id: String,
    standard: String,
    representation: String,
    mimes: Vec<String>,
    extensions: Vec<String>,
    is_binary: bool,
    aliases: Vec<String>,
    neutral: bool,
    status: String,
    #[value(default)]
    owner: bool,
    #[value(default, skip_serializing_if = "Option::is_none")]
    sniff: Option<RepresentationSniff>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    package: Option<RepresentationPackage>,
}

/// 🗜️ Bounded content check of a zip-based (OPC) representation: the package must name a main part whose content type is one of `main_part_content_types`, and the root namespace of that part selects the `subset` editor of the same artifact standard.
#[derive(Clone, value_derive::FromValue, value_derive::ToValue)]
#[value(deny_unknown_fields)]
struct RepresentationPackage {
    main_part_content_types: Vec<String>,
    dialects: Vec<RepresentationPackageDialect>,
}

#[derive(Clone, value_derive::FromValue, value_derive::ToValue)]
#[value(deny_unknown_fields)]
struct RepresentationPackageDialect {
    subset: String,
    namespace: String,
}

/// 🔬 Cheap bounded content check naming one revision among representations that share a claim set: any `contains` ASCII needle inside the first `window` bytes selects it.
#[derive(Clone, value_derive::FromValue, value_derive::ToValue)]
#[value(deny_unknown_fields)]
struct RepresentationSniff {
    window: u32,
    contains: Vec<String>,
}

#[derive(Clone, value_derive::FromValue, value_derive::ToValue)]
#[value(deny_unknown_fields)]
struct Codec {
    id: String,
    status: String,
    from: String,
    to: String,
    executable_registration: bool,
    #[value(default, skip_serializing_if = "Option::is_none")]
    native_factory: Option<NativeCodecBinding>,
}

/// 🪢 Schema binding of one native codec. `extension` is the CODEC key of the artifact's `ArtifactDsl::EXTENSION`, not a file extension: it may be `semio` (the DSL text snapshot of a binary format such as avi, bcf, mp3, mp4) and is deliberately independent of `representations[].extensions`, whose declared order alone decides file-name resolution and export naming.
#[derive(Clone, value_derive::FromValue, value_derive::ToValue)]
#[value(deny_unknown_fields)]
struct NativeCodecBinding {
    factory_id: String,
    artifact_kind: String,
    artifact_schema: String,
    extension: String,
    pack_schema_hash: String,
    runtime_capability_id: String,
}

#[derive(Clone, value_derive::FromValue, value_derive::ToValue)]
#[value(deny_unknown_fields)]
struct ExecutableLeaf {
    id: String,
    status: String,
    executable_registration: bool,
}

#[derive(Clone, value_derive::FromValue, value_derive::ToValue)]
#[value(deny_unknown_fields)]
struct Resource {
    id: String,
    external_reference_policy: String,
    status: String,
}

#[derive(Clone, value_derive::FromValue, value_derive::ToValue)]
#[value(deny_unknown_fields)]
struct Localized {
    id: String,
    locale: String,
    name: String,
    description: String,
    status: String,
}

#[derive(Clone, value_derive::FromValue, value_derive::ToValue)]
#[value(deny_unknown_fields)]
struct Conformance {
    id: String,
    status: String,
    fixtures: Vec<String>,
}

#[derive(Clone, value_derive::FromValue, value_derive::ToValue)]
#[value(deny_unknown_fields)]
struct RuntimeCapability {
    id: String,
    category: String,
    descriptor: String,
    claims: Vec<RuntimeClaim>,
}

#[derive(Clone, value_derive::FromValue, value_derive::ToValue)]
#[value(deny_unknown_fields)]
struct RuntimeClaim {
    namespace: String,
    value: String,
}

#[derive(Clone, value_derive::FromValue, value_derive::ToValue)]
#[value(deny_unknown_fields)]
struct Ledger {
    normative_source: Option<String>,
    publication_date: Option<String>,
    source_checksum: Option<String>,
    redistribution_status: String,
    clauses_or_features: Vec<String>,
    profiles: Vec<String>,
    registered_code_points: Vec<String>,
    read: String,
    write: String,
    lossless: String,
    canonical: String,
    validators: Vec<String>,
    mutations: Vec<String>,
    inferences: Vec<String>,
    fixtures: Vec<String>,
}

fn failure(message: impl Into<String>) -> PluginAssemblyError {
    PluginAssemblyError::new("stdio.definition", message)
}

fn source(schema: &str) -> Result<Source, PluginAssemblyError> {
    if schema.len() > 2 * 1024 * 1024 {
        return Err(failure("artifact definition exceeds 2 MiB"));
    }
    semio_framework_pack_json::from_json_str(schema, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| failure(format!("cannot parse artifact definition: {error}")))
}

/// 📏️ Counts the owned schema documents this process has parsed and validated.
pub fn artifact_definition_parse_count() -> usize {
    DEFINITION_PARSES.load(std::sync::atomic::Ordering::Relaxed)
}

/// 🔁️ How many times an artifact definition has been ASKED for — cache hits included.
///
/// The denominator of the same law: `lookups / parses` is the multiplier the memo removes, measured
/// rather than argued. It is what makes "assembling the component walks the catalog several times
/// over" a number in a test instead of a claim in a report.
pub fn artifact_definition_lookup_count() -> usize {
    DEFINITION_LOOKUPS.load(std::sync::atomic::Ordering::Relaxed)
}

static DEFINITION_PARSES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static DEFINITION_LOOKUPS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// 📖️ Memoizes a validated static schema by address, once under the shared lock.
/// Failed schemas remain uncached so each caller receives the same refusal.
fn validated_source(schema: &'static str) -> Result<&'static Source, PluginAssemblyError> {
    static CACHE: std::sync::Mutex<Vec<(usize, &'static Source)>> = std::sync::Mutex::new(Vec::new());
    let key = schema.as_ptr() as usize;
    DEFINITION_LOOKUPS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let mut entries = CACHE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(parsed) = entries.iter().find(|(address, _)| *address == key).map(|(_, parsed)| *parsed) {
        return Ok(parsed);
    }
    let parsed = source(schema)?;
    validate(&parsed)?;
    DEFINITION_PARSES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let parsed: &'static Source = Box::leak(Box::new(parsed));
    entries.push((key, parsed));
    Ok(parsed)
}

fn descriptor<T: semio_framework_value::ToValue>(value: &T) -> Vec<u8> {
    semio_framework_pack_json::to_json_string(value).into_bytes()
}

fn id(value: &str) -> Result<(), PluginAssemblyError> {
    ArtifactIdentity::parse(value).map(|_| ()).map_err(PluginAssemblyError::definition)
}

fn child<'a>(identity: &'a str, owner: &str, namespace: &str) -> Result<&'a str, PluginAssemblyError> {
    identity.strip_prefix(&format!("{owner}.{namespace}.")).filter(|value| !value.contains('.')).ok_or_else(|| failure(format!("{identity:?} is not a direct {namespace} leaf of {owner}")))
}

fn versioned_leaf(identity: &str, prefix: &str) -> Result<(), PluginAssemblyError> {
    let leaf = identity.strip_prefix(prefix).ok_or_else(|| failure(format!("{identity:?} is not owned by {prefix:?}")))?;
    let (semantic, version) = leaf.rsplit_once(".v").ok_or_else(|| failure(format!("{identity:?} must end in a canonical vN leaf")))?;
    if semantic.is_empty() || semantic.contains('.') || version.is_empty() || !version.bytes().all(|byte| byte.is_ascii_digit()) || version.starts_with('0') {
        return Err(failure(format!("{identity:?} must end in a canonical vN leaf")));
    }
    id(identity)
}

fn leaf_kind(category: &str) -> Result<ArtifactCapabilityKind, PluginAssemblyError> {
    match category {
        "schema" => Ok(ArtifactCapabilityKind::schema()),
        "inference" => Ok(ArtifactCapabilityKind::inference()),
        "codec" => Ok(ArtifactCapabilityKind::codec()),
        "representation" => Ok(ArtifactCapabilityKind::representation()),
        "grammar" => Ok(ArtifactCapabilityKind::grammar()),
        "composer" => Ok(ArtifactCapabilityKind::composer()),
        "subset-validator" => Ok(ArtifactCapabilityKind::subset_validator()),
        _ => Err(failure(format!("unknown runtime capability category {category:?}"))),
    }
}

fn representation_claims(item: &Representation) -> BTreeSet<(String, String)> {
    item.mimes.iter().map(|value| ("mime".into(), value.clone())).chain(item.extensions.iter().map(|value| ("extension".into(), value.clone()))).collect()
}

fn runtime_claims(item: &RuntimeCapability) -> BTreeSet<(String, String)> {
    item.claims.iter().map(|claim| (claim.namespace.clone(), claim.value.clone())).collect()
}

fn runtime_standard<'a>(standards: impl IntoIterator<Item = &'a str>, identity: &str, category: &str) -> Result<&'a str, PluginAssemblyError> {
    standards.into_iter().find(|standard| identity.starts_with(&format!("{standard}.{category}."))).ok_or_else(|| failure(format!("runtime capability {identity:?} has no declared owning standard")))
}

fn expected_executable_ids(source: &Source) -> BTreeSet<String> {
    source
        .codecs
        .iter()
        .map(|item| (&item.id, item.executable_registration))
        .chain(source.mutations.iter().map(|item| (&item.id, item.executable_registration)))
        .chain(source.inferences.iter().map(|item| (&item.id, item.executable_registration)))
        .filter(|(_, registered)| *registered)
        .map(|(identity, _)| identity.clone())
        .collect()
}

fn same(label: &str, left: impl IntoIterator<Item = String>, right: impl IntoIterator<Item = String>) -> Result<(), PluginAssemblyError> {
    if left.into_iter().collect::<BTreeSet<_>>() != right.into_iter().collect::<BTreeSet<_>>() {
        return Err(failure(format!("{label} diverges from its schema collection")));
    }
    Ok(())
}

/// 🧾️ Every contract violation of one artifact definition in one pass, each naming the offending identity.
fn violations(source: &Source) -> Vec<PluginAssemblyError> {
    let owner = format!("s.stdio.{}", source.artifact);
    let mut found = Vec::new();
    let mut check = |result: Result<(), PluginAssemblyError>| {
        if let Err(error) = result {
            found.push(error);
        }
    };
    if source.definition_version != 1 {
        check(Err(failure(format!("{owner} must use definition_version 1, found {}", source.definition_version))));
    }
    if source.id != owner {
        check(Err(failure(format!("definition id {:?} must be {owner:?}", source.id))));
    }
    if source.standards.is_empty()
        || source.profiles.is_empty()
        || source.source_dialects.is_empty()
        || source.representations.is_empty()
        || source.resources.is_empty()
        || source.localized_descriptors.len() != 2
        || source.conformance_suites.is_empty()
    {
        check(Err(failure(format!("{owner} omits a required collection"))));
    }
    check(id(&source.id));
    let standards = source.standards.iter().map(|item| item.id.clone()).collect::<BTreeSet<_>>();
    for item in &source.standards {
        check((|| {
            if item.id != format!("{owner}.standard.{}", item.revision) {
                return Err(failure(format!("invalid standard {}", item.id)));
            }
            if item.status == "unverified" && (item.normative_source.is_some() || item.publication_date.is_some() || item.source_checksum.is_some() || item.redistribution_status != "unknown" || !item.clauses_or_features.is_empty()) {
                return Err(failure(format!("unverified standard {} carries unverifiable provenance", item.id)));
            }
            if item.status == "verified" && (item.normative_source.is_none() || item.publication_date.is_none() || item.source_checksum.is_none() || item.redistribution_status == "unknown" || item.clauses_or_features.is_empty()) {
                return Err(failure(format!("verified standard {} lacks provenance", item.id)));
            }
            if !matches!(item.status.as_str(), "unverified" | "verified") {
                return Err(failure(format!("standard {} declares invalid status {:?}; expected unverified or verified", item.id, item.status)));
            }
            id(&item.id)
        })());
    }
    for item in &source.profiles {
        check((|| {
            if !standards.contains(&item.standard) {
                return Err(failure(format!("profile {} references unknown standard {}", item.id, item.standard)));
            }
            if item.id != format!("{}.profile.{}", item.standard, item.profile) {
                return Err(failure(format!("profile {} must be named {}.profile.{}", item.id, item.standard, item.profile)));
            }
            if !matches!(item.status.as_str(), "unimplemented" | "opaque" | "implemented") {
                return Err(failure(format!("profile {} declares invalid status {:?}; expected unimplemented, opaque or implemented", item.id, item.status)));
            }
            id(&item.id)
        })());
    }
    for item in &source.source_dialects {
        check((|| {
            if !standards.contains(&item.standard) {
                return Err(failure(format!("source dialect {} references unknown standard {}", item.id, item.standard)));
            }
            if item.id != format!("{}.dialect.{}", item.standard, item.dialect) {
                return Err(failure(format!("source dialect {} must be named {}.dialect.{}", item.id, item.standard, item.dialect)));
            }
            if !matches!(item.status.as_str(), "unimplemented" | "opaque" | "implemented") {
                return Err(failure(format!("source dialect {} declares invalid status {:?}; expected unimplemented, opaque or implemented", item.id, item.status)));
            }
            id(&item.id)
        })());
    }
    for item in &source.representations {
        check((|| {
            if !standards.contains(&item.standard)
                || item.id != format!("{}.representation.{}", item.standard, item.representation)
                || item.extensions.is_empty()
                || item.extensions.iter().any(|extension| !extension.starts_with('.'))
                || item.status != "declared"
            {
                return Err(failure(format!("invalid representation {}", item.id)));
            }
            if item.mimes.iter().collect::<BTreeSet<_>>().len() != item.mimes.len() || item.extensions.iter().collect::<BTreeSet<_>>().len() != item.extensions.len() {
                return Err(failure(format!("duplicate representation claim {}", item.id)));
            }
            id(&item.id)
        })());
    }
    let mut owners_by_claims: BTreeMap<BTreeSet<(String, String)>, (usize, usize)> = BTreeMap::new();
    for item in &source.representations {
        let entry = owners_by_claims.entry(representation_claims(item)).or_default();
        entry.0 += 1;
        entry.1 += usize::from(item.owner);
    }
    let mut needles: BTreeMap<BTreeSet<(String, String)>, BTreeSet<&str>> = BTreeMap::new();
    for item in &source.representations {
        let Some(sniff) = &item.sniff else { continue };
        let owned = needles.entry(representation_claims(item)).or_default();
        if sniff.window == 0 || sniff.window > 65536 || sniff.contains.is_empty() || sniff.contains.iter().any(|needle| needle.is_empty() || !needle.is_ascii() || needle.len() > sniff.window as usize || !owned.insert(needle.as_str())) {
            check(Err(failure(format!("representation {} declares an unbounded, empty, non-ASCII or shared sniff", item.id))));
        }
    }
    for item in &source.representations {
        let Some(package) = &item.package else { continue };
        let subsets: BTreeSet<&str> = package.dialects.iter().map(|dialect| dialect.subset.as_str()).collect();
        let namespaces: BTreeSet<&str> = package.dialects.iter().map(|dialect| dialect.namespace.as_str()).collect();
        if package.main_part_content_types.is_empty()
            || package.main_part_content_types.iter().any(|content_type| content_type.is_empty() || !content_type.is_ascii())
            || package.dialects.iter().any(|dialect| dialect.subset.is_empty() || dialect.subset == "*" || dialect.namespace.is_empty() || !dialect.namespace.is_ascii())
            || subsets.len() != package.dialects.len()
            || namespaces.len() != package.dialects.len()
        {
            check(Err(failure(format!("representation {} declares an empty, non-ASCII or ambiguous package check", item.id))));
        }
    }
    if owners_by_claims.values().any(|(members, owners)| *owners > 1 || (*members > 1 && *owners != 1)) {
        check(Err(failure(format!("{owner} must declare exactly one owner among representations sharing a claim set"))));
    }
    if standards != source.representations.iter().map(|item| item.standard.clone()).collect::<BTreeSet<_>>() {
        check(Err(failure(format!("{owner} must give every declared standard its own representation"))));
    }
    let locales = source.localized_descriptors.iter().map(|item| item.locale.as_str()).collect::<BTreeSet<_>>();
    if locales != BTreeSet::from(["de", "en"]) {
        check(Err(failure(format!("{owner} must own English and German descriptors"))));
    }
    for item in &source.localized_descriptors {
        check((|| {
            if item.id != format!("{owner}.localization.{}", item.locale) || item.name.is_empty() || item.description.is_empty() {
                return Err(failure(format!("invalid localization {}", item.id)));
            }
            id(&item.id)
        })());
    }
    for item in &source.resources {
        check((|| {
            if item.status != "unimplemented" || item.external_reference_policy.is_empty() {
                return Err(failure(format!("invalid resource {}", item.id)));
            }
            child(&item.id, &owner, "resource")?;
            id(&item.id)
        })());
    }
    for item in &source.conformance_suites {
        check((|| {
            if !matches!(item.status.as_str(), "unimplemented" | "implemented" | "verified") {
                return Err(failure(format!("invalid conformance suite {}", item.id)));
            }
            child(&item.id, &owner, "conformance-suite")?;
            id(&item.id)?;
            item.fixtures.iter().try_for_each(|fixture| id(fixture))
        })());
    }
    for item in &source.codecs {
        check((|| {
            let standard = source.standards.iter().find(|standard| item.id.starts_with(&format!("{}.codec.", standard.id))).ok_or_else(|| failure(format!("invalid codec {}", item.id)))?;
            versioned_leaf(&item.id, &format!("{}.codec.", standard.id))?;
            if !source.source_dialects.iter().any(|dialect| dialect.id == item.from) || !source.source_dialects.iter().any(|dialect| dialect.id == item.to) || !matches!(item.status.as_str(), "unimplemented" | "implemented" | "verified") {
                return Err(failure(format!("invalid codec {}", item.id)));
            }
            match (&item.native_factory, item.executable_registration) {
                (None, false) => {}
                (Some(binding), true) if matches!(item.status.as_str(), "implemented" | "verified") => {
                    native_codec_hash(&binding.pack_schema_hash).map_err(|error| failure(format!("codec {}: {}", item.id, error.message)))?;
                    if binding.factory_id.is_empty() || binding.artifact_kind.is_empty() || binding.artifact_schema.is_empty() || binding.extension.is_empty() || binding.runtime_capability_id.is_empty() {
                        return Err(failure(format!("codec {} has an incomplete native factory binding", item.id)));
                    }
                }
                _ => return Err(failure(format!("codec {} must bind an exact native factory if and only if it is executable and implemented", item.id))),
            }
            Ok(())
        })());
    }
    for (category, item) in source.mutations.iter().map(|item| ("mutation", item)).chain(source.inferences.iter().map(|item| ("inference", item))) {
        check((|| {
            versioned_leaf(&item.id, &format!("{owner}.{category}."))?;
            if !matches!(item.status.as_str(), "unimplemented" | "implemented" | "verified") {
                return Err(failure(format!("invalid {category} {}", item.id)));
            }
            Ok(())
        })());
    }
    let mut runtime_ids = BTreeSet::new();
    let mut runtime_claim_sets = BTreeSet::new();
    for item in &source.runtime_capabilities {
        check((|| {
            let standard = if matches!(item.category.as_str(), "codec" | "representation") { Some(runtime_standard(source.standards.iter().map(|standard| standard.id.as_str()), &item.id, &item.category)?) } else { None };
            let prefix = standard.map_or_else(|| format!("{owner}.{}.", item.category), |standard| format!("{standard}.{}.", item.category));
            leaf_kind(&item.category)?;
            if item.category == "representation" {
                child(&item.id, standard.expect("representation has a declared owning standard"), "representation")?;
            } else {
                versioned_leaf(&item.id, &prefix)?;
            }
            if item.descriptor.trim().is_empty() || item.claims.is_empty() || !runtime_ids.insert(item.id.clone()) {
                return Err(failure(format!("invalid runtime capability {}", item.id)));
            }
            let claims = runtime_claims(item);
            if claims.len() != item.claims.len()
                || !item.claims.iter().all(|claim| matches!(claim.namespace.as_str(), "schema" | "schema-export" | "codec" | "codec-extension" | "extension" | "mime" | "dialect" | "composition-route" | "validated-dialect" | "grammar") && !claim.value.trim().is_empty())
                || (item.category == "subset-validator" && item.claims.iter().any(|claim| claim.namespace != "validated-dialect"))
                || !runtime_claim_sets.insert((item.category.clone(), claims.clone()))
            {
                return Err(failure(format!("invalid runtime capability claims for {}", item.id)));
            }
            if item.category == "representation" && !source.representations.iter().any(|representation| representation_claims(representation) == claims) {
                return Err(failure(format!("runtime representation {} does not claim a representation leaf", item.id)));
            }
            Ok(())
        })());
    }
    let ledger = &source.support_ledger;
    let states = [&ledger.read, &ledger.write, &ledger.lossless, &ledger.canonical];
    if !states.into_iter().all(|state| matches!(state.as_str(), "unimplemented" | "opaque" | "implemented")) {
        check(Err(failure(format!("{owner} has an invalid support state"))));
    }
    if states.into_iter().any(|state| state == "implemented")
        && (ledger.normative_source.is_none()
            || ledger.publication_date.is_none()
            || ledger.source_checksum.is_none()
            || ledger.redistribution_status == "unknown"
            || ledger.clauses_or_features.is_empty()
            || ledger.validators.is_empty()
            || ledger.fixtures.is_empty())
    {
        check(Err(failure(format!("{owner} claims implementation without normative, validator, and fixture evidence"))));
    }
    check(same("ledger profiles", ledger.profiles.clone(), source.profiles.iter().map(|item| item.id.clone())));
    check(same("ledger code points", ledger.registered_code_points.clone(), source.source_dialects.iter().flat_map(|item| item.registered_code_points.clone())));
    check(same("ledger mutations", ledger.mutations.clone(), source.mutations.iter().map(|item| item.id.clone())));
    check(same("ledger inferences", ledger.inferences.clone(), source.inferences.iter().map(|item| item.id.clone())));
    check(same("ledger fixtures", ledger.fixtures.clone(), source.conformance_suites.iter().flat_map(|item| item.fixtures.clone())));
    let local = source
        .profiles
        .iter()
        .map(|item| item.id.clone())
        .chain(source.resources.iter().map(|item| item.id.clone()))
        .chain(source.codecs.iter().map(|item| item.id.clone()))
        .chain(source.mutations.iter().map(|item| item.id.clone()))
        .chain(source.inferences.iter().map(|item| item.id.clone()))
        .chain(source.conformance_suites.iter().flat_map(|item| std::iter::once(item.id.clone()).chain(item.fixtures.clone())))
        .collect::<BTreeSet<_>>();
    for reference in ledger.validators.iter().chain(&ledger.mutations).chain(&ledger.inferences).chain(&ledger.fixtures) {
        if !local.contains(reference) {
            check(Err(failure(format!("{owner} ledger reference {reference:?} does not resolve locally"))));
        }
    }
    found
}

/// 🧾️ Refuses a definition with every violation at once, naming the artifact and the file it was authored in.
fn validate(source: &Source) -> Result<(), PluginAssemblyError> {
    let found = violations(source);
    if found.is_empty() {
        return Ok(());
    }
    let listed = found.iter().map(|error| error.message.clone()).collect::<Vec<_>>().join("\n  - ");
    Err(failure(format!("artifact definition {} ({}/📜️artifact-definition.json) has {} violation(s):\n  - {listed}", source.id, source.directory, found.len())))
}

fn executable_mappings(executables: impl IntoIterator<Item = ArtifactExecutable>) -> Result<BTreeMap<String, ArtifactExecutableIdentity>, PluginAssemblyError> {
    let mut mappings = BTreeMap::new();
    for executable in executables {
        if mappings.insert(executable.identity.clone(), executable.executable).is_some() {
            return Err(failure(format!("repeated executable mapping {}", executable.identity)));
        }
    }
    Ok(mappings)
}

fn declared_capability<T: semio_framework_value::ToValue>(mappings: &BTreeMap<String, ArtifactExecutableIdentity>, identity: &str, kind: ArtifactCapabilityKind, value: &T) -> Result<ArtifactCapability, PluginAssemblyError> {
    let mut capability = ArtifactCapability::new(ArtifactIdentity::parse(identity).map_err(PluginAssemblyError::definition)?, kind).descriptor(descriptor(value)).map_err(PluginAssemblyError::definition)?;
    if capability.kind() == &ArtifactCapabilityKind::inference() {
        capability = capability.claim(ArtifactIdentityClaim::new(ArtifactIdentityNamespace::schema(), identity).map_err(PluginAssemblyError::definition)?).map_err(PluginAssemblyError::definition)?;
    }
    if let Some(executable) = mappings.get(identity) {
        capability = capability.executable(*executable);
    }
    Ok(capability)
}

fn runtime_capability(item: &RuntimeCapability) -> Result<ArtifactCapability, PluginAssemblyError> {
    let mut capability = ArtifactCapability::new(ArtifactIdentity::parse(&item.id).map_err(PluginAssemblyError::definition)?, leaf_kind(&item.category)?).descriptor(item.descriptor.as_bytes().to_vec()).map_err(PluginAssemblyError::definition)?;
    for claim in &item.claims {
        capability = capability
            .claim(ArtifactIdentityClaim::new(ArtifactIdentityNamespace::parse(&claim.namespace).map_err(PluginAssemblyError::definition)?, &claim.value).map_err(PluginAssemblyError::definition)?)
            .map_err(PluginAssemblyError::definition)?;
    }
    Ok(capability)
}

fn build(source: &Source, mappings: &BTreeMap<String, ArtifactExecutableIdentity>) -> Result<ArtifactDefinition, PluginAssemblyError> {
    let mut definition = ArtifactDefinition::stdio(&source.artifact).map_err(PluginAssemblyError::definition)?;
    for item in &source.standards {
        definition = definition.capability(declared_capability(mappings, &item.id, ArtifactCapabilityKind::standard(), item)?).map_err(PluginAssemblyError::definition)?;
    }
    for item in &source.profiles {
        definition = definition.capability(declared_capability(mappings, &item.id, ArtifactCapabilityKind::profile(), item)?).map_err(PluginAssemblyError::definition)?;
    }
    for item in &source.source_dialects {
        definition = definition.capability(declared_capability(mappings, &item.id, ArtifactCapabilityKind::source_dialect(), item)?).map_err(PluginAssemblyError::definition)?;
    }
    for item in &source.representations {
        definition = definition.capability(declared_capability(mappings, &item.id, ArtifactCapabilityKind::representation(), item)?).map_err(PluginAssemblyError::definition)?;
    }
    for item in &source.codecs {
        definition = definition.capability(declared_capability(mappings, &item.id, ArtifactCapabilityKind::codec(), item)?).map_err(PluginAssemblyError::definition)?;
    }
    for item in &source.mutations {
        definition = definition.capability(declared_capability(mappings, &item.id, ArtifactCapabilityKind::mutation(), item)?).map_err(PluginAssemblyError::definition)?;
    }
    for item in &source.inferences {
        definition = definition.capability(declared_capability(mappings, &item.id, ArtifactCapabilityKind::inference(), item)?).map_err(PluginAssemblyError::definition)?;
    }
    for item in &source.runtime_capabilities {
        definition = definition.capability(runtime_capability(item)?).map_err(PluginAssemblyError::definition)?;
    }
    for item in &source.resources {
        definition = definition.resource(child(&item.id, &source.id, "resource")?, descriptor(item)).map_err(PluginAssemblyError::definition)?;
    }
    for item in &source.localized_descriptors {
        definition = definition.localization(ArtifactLocale::parse(&item.locale).map_err(PluginAssemblyError::definition)?, format!("{}\n{}", item.name, item.description), descriptor(item)).map_err(PluginAssemblyError::definition)?;
    }
    for item in &source.conformance_suites {
        definition = definition.conformance_suite(child(&item.id, &source.id, "conformance-suite")?, descriptor(item)).map_err(PluginAssemblyError::definition)?;
    }
    definition.validate_stdio().map_err(PluginAssemblyError::definition)?;
    Ok(definition)
}

/// 🧾 Parses and builds a schema with no executable registrations.
pub fn definition_from_schema(schema: &'static str) -> Result<ArtifactDefinition, PluginAssemblyError> {
    definition_from_schema_with_executables(schema, [])
}

/// 🪶 Builds the semantic definition and its authored registration identities without binding executable addresses.
pub fn catalog_definition_from_schema(schema: &str) -> Result<CatalogArtifactDefinition, PluginAssemblyError> {
    let source = source(schema)?;
    validate(&source)?;
    let executable_ids = expected_executable_ids(&source);
    let mappings = executable_ids.iter().map(|identity| (identity.clone(), ArtifactExecutableIdentity::named(identity))).collect();
    let definition = build(&source, &mappings)?;
    let native_codecs = source.codecs.iter().filter_map(|codec| codec.native_factory.as_ref().map(|binding| (codec, binding))).map(|(codec, binding)| {
        validate_native_codec_binding(&source, codec, binding)?;
        Ok(CatalogNativeCodec {
            factory_id: binding.factory_id.clone(),
            descriptor_codec_id: codec.id.clone(),
            runtime_capability_id: binding.runtime_capability_id.clone(),
            artifact_kind: binding.artifact_kind.clone(),
            schema: binding.artifact_schema.clone(),
            extension: binding.extension.clone(),
            pack_schema_hash: native_codec_hash(&binding.pack_schema_hash)?,
        })
    }).collect::<Result<_, PluginAssemblyError>>()?;
    Ok(CatalogArtifactDefinition { definition, executable_ids, native_codecs })
}

/// 📖 The artifact semantics available from the authored definition alone.
pub struct CatalogArtifactDefinition {
    pub definition: ArtifactDefinition,
    pub executable_ids: BTreeSet<String>,
    pub native_codecs: Vec<CatalogNativeCodec>,
}

/// 🔖 The schema's native codec registration, without an executable factory.
pub struct CatalogNativeCodec {
    pub factory_id: String,
    pub descriptor_codec_id: String,
    pub runtime_capability_id: String,
    pub artifact_kind: String,
    pub schema: String,
    pub extension: String,
    pub pack_schema_hash: [u8; 32],
}

/// 🧷 Parses one schema and binds its complete declared executable set.
pub fn definition_from_schema_with_executables(schema: &'static str, executables: impl IntoIterator<Item = ArtifactExecutable>) -> Result<ArtifactDefinition, PluginAssemblyError> {
    let source = validated_source(schema)?;
    let mappings = executable_mappings(executables)?;
    let divergence = executable_divergence(&source, &mappings);
    if !divergence.is_empty() {
        return Err(failure(format!("{} executable mappings diverge from schema registrations: {}", source.id, divergence.join("; "))));
    }
    build(&source, &mappings)
}

/// 🧮 Names every schema registration without an executable mapping and every executable mapping without a schema registration.
fn executable_divergence(source: &Source, mappings: &BTreeMap<String, ArtifactExecutableIdentity>) -> Vec<String> {
    let expected = expected_executable_ids(source);
    let mapped = mappings.keys().cloned().collect::<BTreeSet<_>>();
    let missing = expected.difference(&mapped).map(|identity| format!("missing executable mapping for {identity}"));
    let unregistered = mapped.difference(&expected).map(|identity| format!("executable mapping {identity} has no schema registration"));
    missing.chain(unregistered).collect()
}

/// 🧷 Binds an executable artifact root to the definition it owns.
pub fn runtime_assembly(artifact: &'static str, definition: ArtifactDefinition, declaration: fn(ArtifactDefinition) -> Result<ArtifactDeclaration, ArtifactDefinitionError>) -> Result<ArtifactAssembly, PluginAssemblyError> {
    if definition.identity().as_str() != format!("s.stdio.{artifact}") {
        return Err(failure(format!("runtime artifact {artifact} received definition {}", definition.identity())));
    }
    definition.validate_stdio().map_err(PluginAssemblyError::definition)?;
    declaration(definition).map(|declaration| ArtifactAssembly::Runtime(Box::new(declaration))).map_err(PluginAssemblyError::definition)
}

/// 🛤️ Publishes the io mechanism rows one artifact owns; publishing the same rows again is accepted.
pub fn register_io_entries(artifact: &'static str, entries: &'static [kernel::io::io_mechanism::IoEntry]) -> Result<(), PluginAssemblyError> {
    kernel::io::io_mechanism::io_register(entries).map_err(|error| failure(format!("{artifact} io registration: {error}")))
}

/// 🧾 Preserves a schema-only artifact without fabricating runtime capabilities.
pub fn definition_only_assembly(artifact: &'static str, definition: ArtifactDefinition) -> Result<ArtifactAssembly, PluginAssemblyError> {
    if definition.identity().as_str() != format!("s.stdio.{artifact}") {
        return Err(failure(format!("definition-only artifact {artifact} received definition {}", definition.identity())));
    }
    Ok(ArtifactAssembly::Definition(definition))
}

/// 🏷 The SHORT format id the catalog is resolved by — the representation's own FIRST extension
/// without its dot (`step`, `obj`, `stl`, `glb`, `png`, …). `format_descriptor` keys a row by
/// `kind_id`, `short_id` and every alias, and the short spelling is the vocabulary every codec and
/// exporter speaks: `SolidExporter::format_kind` answers `"step"`/`"obj"`/`"stl"`/`"glb"`
/// (`🧿️semio/…/🧊️brep/🧬️schema/⚙️engine/🦀️.rs`), `export_process3d_model` looks the answer straight
/// up in the catalog, and `OsHostCodecFormat.short_id` hands the same spelling to the host. Publishing
/// the fully qualified representation id in BOTH slots left those lookups unresolvable — the
/// `unknown process export format kind 'step'` class — while `kind_id` keeps the qualified identity.
fn representation_short_id(representation: &Representation) -> Result<String, PluginAssemblyError> {
    representation
        .extensions
        .first()
        .and_then(|extension| extension.strip_prefix('.'))
        .filter(|short| !short.is_empty())
        .map(str::to_string)
        .ok_or_else(|| failure(format!("representation {} carries no extension to name its short format id", representation.id)))
}

fn source_format_descriptors(source: &Source) -> Result<Vec<FormatDescriptor>, PluginAssemblyError> {
    source
        .runtime_capabilities
        .iter()
        .filter(|capability| capability.category == "representation")
        .filter_map(|capability| source.representations.iter().filter(|representation| representation_claims(representation) == runtime_claims(capability)).min_by(|left, right| (!left.owner, &left.id).cmp(&(!right.owner, &right.id))))
        .map(|representation| {
            let english = source.localized_descriptors.iter().find(|item| item.locale == "en").ok_or_else(|| failure(format!("{} has no English descriptor", source.id)))?;
            Ok(FormatDescriptor {
                kind_id: representation.id.clone(),
                short_id: representation_short_id(representation)?,
                aliases: representation.aliases.clone(),
                mimes: representation.mimes.clone(),
                extensions: representation.extensions.clone(),
                name: english.name.clone(),
                full_name: english.description.clone(),
                neutral: representation.neutral,
                dir_name: source.directory.clone(),
                is_binary: representation.is_binary,
            })
        })
        .collect()
}

/// 🗂 Derives one artifact's formats strictly from its local schema.
pub fn format_descriptors(schema: &'static str) -> Result<Vec<FormatDescriptor>, ArtifactDefinitionError> {
    let values = validated_source(schema).and_then(source_format_descriptors);
    values.map_err(|error| ArtifactDefinitionError::new("stdio.format", error.to_string()))
}

/// 📋 Returns catalog validation data derived from one local schema.
pub fn schema_summary(schema: &'static str) -> Result<ArtifactSchemaSummary, PluginAssemblyError> {
    let source = validated_source(schema)?;
    Ok(ArtifactSchemaSummary {
        identity: source.id.clone(),
        artifact: source.artifact.clone(),
        directory: source.directory.clone(),
        dependencies: source.dependencies.clone(),
        representations: source.representations.iter().map(|item| ArtifactRepresentationClaims { mimes: item.mimes.clone(), extensions: item.extensions.clone() }).collect(),
        source_dialects: source.source_dialects.iter().map(|item| item.id.clone()).collect(),
        runtime_capabilities: source.runtime_capabilities.iter().map(|item| item.id.clone()).collect(),
        formats: source_format_descriptors(&source)?,
    })
}

fn capability_counts<T>(items: &[T], status: impl Fn(&T) -> &str, registered: impl Fn(&T) -> bool) -> (usize, usize, usize, usize) {
    (items.len(), items.iter().filter(|item| registered(item)).count(), items.iter().filter(|item| status(item) == "implemented").count(), items.iter().filter(|item| status(item) == "verified").count())
}

/// 📊 Derives an honest capability ledger from one local schema.
pub fn capability_ledger(schema: &'static str) -> Result<CapabilityLedger, PluginAssemblyError> {
    let source = validated_source(schema)?;
    let mut ledger = CapabilityLedger::default();
    let (declared, registered, implemented, verified) = capability_counts(&source.codecs, |item| &item.status, |item| item.executable_registration);
    ledger.declared.codecs = declared;
    ledger.registered.codecs = registered;
    ledger.implemented.codecs = implemented;
    ledger.verified.codecs = verified;
    let (declared, registered, implemented, verified) = capability_counts(&source.mutations, |item| &item.status, |item| item.executable_registration);
    ledger.declared.mutations = declared;
    ledger.registered.mutations = registered;
    ledger.implemented.mutations = implemented;
    ledger.verified.mutations = verified;
    let (declared, registered, implemented, verified) = capability_counts(&source.inferences, |item| &item.status, |item| item.executable_registration);
    ledger.declared.inferences = declared;
    ledger.registered.inferences = registered;
    ledger.implemented.inferences = implemented;
    ledger.verified.inferences = verified;
    Ok(ledger)
}

/// 🔏 Parses a nonzero lowercase SHA-256 value used by a codec schema binding.
pub fn native_codec_hash(value: &str) -> Result<[u8; 32], PluginAssemblyError> {
    if value.len() != 64 {
        return Err(failure("native codec pack schema hash must contain exactly 64 lowercase hexadecimal digits"));
    }
    let mut hash = [0u8; 32];
    for (index, chunk) in value.as_bytes().as_chunks::<2>().0.iter().enumerate() {
        let digit = |byte| match byte {
            b'0'..=b'9' => Some(byte - b'0'),
            b'a'..=b'f' => Some(byte - b'a' + 10),
            _ => None,
        };
        let high = digit(chunk[0]).ok_or_else(|| failure("native codec pack schema hash must use lowercase hexadecimal"))?;
        let low = digit(chunk[1]).ok_or_else(|| failure("native codec pack schema hash must use lowercase hexadecimal"))?;
        hash[index] = high * 16 + low;
    }
    if hash == [0; 32] {
        return Err(failure("native codec pack schema hash must be nonzero"));
    }
    Ok(hash)
}

fn validate_native_codec_binding(source: &Source, item: &Codec, binding: &NativeCodecBinding) -> Result<(), PluginAssemblyError> {
    let runtime = source.runtime_capabilities.iter().find(|capability| capability.id == binding.runtime_capability_id).ok_or_else(|| failure(format!("codec {} names missing runtime capability {}", item.id, binding.runtime_capability_id)))?;
    let extension_claim = ArtifactIdentityClaim::codec_extension(&binding.artifact_schema, &binding.extension).map_err(PluginAssemblyError::definition)?;
    let expected_claims = BTreeSet::from([("codec".to_owned(), binding.artifact_schema.clone()), (extension_claim.namespace().as_str().to_owned(), extension_claim.value().to_owned())]);
    if runtime.category != "codec" || runtime_claims(runtime) != expected_claims {
        return Err(failure(format!("codec {} native factory binding differs from its runtime capability", item.id)));
    }
    Ok(())
}

fn native_codec_binding<'a>(source: &'a Source, factory: &NativeCodecFactory) -> Result<(&'a Codec, &'a NativeCodecBinding), PluginAssemblyError> {
    let item = source.codecs.iter().find(|codec| codec.native_factory.as_ref().is_some_and(|binding| binding.factory_id == factory.id)).ok_or_else(|| failure(format!("native factory {} has no schema binding", factory.id)))?;
    let binding = item.native_factory.as_ref().expect("filtered native binding");
    validate_native_codec_binding(source, item, binding)?;
    let kind = (factory.kind)();
    let codec = (factory.codec)();
    if factory.artifact != source.artifact
        || kind.id != binding.artifact_kind
        || codec.schema != binding.artifact_schema
        || codec.extension != binding.extension
        || codec.pack_schema_hash != native_codec_hash(&binding.pack_schema_hash)?
    {
        return Err(failure(format!("codec {} native factory binding does not exactly match its artifact kind, runtime capability, schema, extension, and pack hash", item.id)));
    }
    Ok((item, binding))
}

/// 🧷 Derives actual executable identities for an artifact's schema-authorized codecs.
pub fn native_codec_executables(schema: &'static str, factories: &[NativeCodecFactory]) -> Result<Vec<ArtifactExecutable>, PluginAssemblyError> {
    let source = validated_source(schema)?;
    let expected = source.codecs.iter().filter(|codec| codec.executable_registration).count();
    if factories.len() != expected {
        return Err(failure(format!("{} exposes {} native factories, expected {expected}", source.id, factories.len())));
    }
    factories
        .iter()
        .map(|factory| {
            let (codec, _) = native_codec_binding(&source, factory)?;
            Ok(ArtifactExecutable::named(codec.id.clone()))
        })
        .collect()
}

/// 🪢 Validates and emits native codec receipts for one artifact contribution.
pub fn native_codec_factory_receipts(contribution: &ArtifactContribution, plugin_id: &'static str, package_id: impl Into<String>, package_version: &'static str) -> Result<Vec<NativeCodecFactoryReceipt>, PluginAssemblyError> {
    let source = validated_source(contribution.schema)?;
    if contribution.identity != source.artifact {
        return Err(failure(format!("contribution {} differs from schema artifact {}", contribution.identity, source.artifact)));
    }
    let factories = (contribution.native_codecs)();
    let expected = source.codecs.iter().filter(|codec| codec.executable_registration).count();
    if factories.len() != expected {
        return Err(failure(format!("{} exposes {} native factories, expected {expected}", source.id, factories.len())));
    }
    let package_id = package_id.into();
    let mut ids = BTreeSet::new();
    let mut descriptor_ids = BTreeSet::new();
    let mut receipt_keys = BTreeSet::new();
    let mut receipts = Vec::with_capacity(factories.len());
    for factory in factories {
        let (item, binding) = native_codec_binding(&source, &factory)?;
        if !ids.insert(factory.id) || !descriptor_ids.insert(item.id.clone()) || !receipt_keys.insert((binding.artifact_kind.clone(), binding.artifact_schema.clone())) {
            return Err(failure(format!("{} native codec factories are not bijective", source.id)));
        }
        let receipt = NativeCodecFactoryReceipt {
            plugin_id,
            package_id: package_id.clone(),
            package_version,
            factory_id: binding.factory_id.clone(),
            descriptor_codec_id: item.id.clone(),
            runtime_capability_id: binding.runtime_capability_id.clone(),
            artifact_kind: binding.artifact_kind.clone(),
            schema: binding.artifact_schema.clone(),
            pack_schema_hash: native_codec_hash(&binding.pack_schema_hash)?,
            extension: binding.extension.clone(),
            factory: factory.codec,
        };
        receipt.instantiate()?;
        receipts.push(receipt);
    }
    Ok(receipts)
}

#[cfg(test)]
#[path = "../🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

#[cfg(test)]
#[path = "../🧪️tests/📇️contributions/🦀️.rs"]
mod contribution_tests;

#[cfg(test)]
#[path = "../🧪️tests/🗿️bundled-definitions/🦀️.rs"]
mod bundled_definitions;

#[cfg(test)]
#[path = "../🧪️tests/🌳️artifact-tree-coverage/🦀️.rs"]
mod artifact_tree_coverage;
