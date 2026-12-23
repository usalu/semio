//! 🛂️ MICROKERNEL-POOLED-ACTOR-PLUGIN-RUNTIME (A2, design-abi.md §1 + §3; E2-builder-descriptor
//! wires the real assembly). `describe::describe` — build-time only, never called at runtime by the
//! OS. Builds a real `manifest::PackageDescriptor` from the SAME `Plugin`/`PluginManifest` bundle
//! `plugin_runtime::plugin_manifest()` already exposes, plus the builder-declared descriptor extras
//! `plugin_runtime::plugin_descriptor_extras()` carries (`PluginBuilder::try_build()`,
//! `🏗️builder/🦀️.rs`, E2's own owned path — see `PluginDescriptorExtras`'s doc for why
//! these live in a thread-local rather than on `Plugin`/`PluginManifest` themselves).
//!
//! `hashes` stay unbound (omitted on the wire): the descriptor `describe()` answers is SEMANTIC and equal
//! under every build profile. Byte identity — the shipped component's SHA-256 — lives in the generated
//! `ComponentReceiptV1` the describe stage writes beside the shipped bytes, and a deployed descriptor is
//! bound to those bytes only when a module page or a trusted-catalog generation is materialized
//! (ticket 26/09/23 wave A2).

use semio_framework::{kernel, AppDefinition, AssetDeclaration, ComposerEntryDescriptor, ContributedInferenceMetadata, ContributionSet, ExecutionProtocol, FileTypeContribution, IoEntryDescriptor, IoEntryDirection, MediaClass, MediaForm, MediaType, PackageDescriptor, PackageRole, PanelTabDefinition, PluginManifest};
use semio_os_kernel::io;

/// 📚️ The largest example document body a descriptor still carries inline.
///
/// A descriptor is a catalog document bounded at 4 MiB
/// (`DOCUMENT_EXECUTION_TARGET_DESCRIPTOR_MAX_BYTES`, `📇️directory/🧬️schema/🦀️.rs`), and
/// `ExampleDefinition.artifact_json` is the one field inside it that is unbounded by construction:
/// it is a whole authored document. Measured over all 46 committed descriptors on 2026-09-20
/// (`🎫️…/🗑️generated/ex1-example-body-census.txt`), the largest legitimate inline body is
/// `🌍️gis`'s 118 153 B, while `🧩️puzzle`'s `capsule-dream` is **3 577 295 B — 84.9 % of that
/// descriptor**, and is the sole reason `🧩️puzzle` is the one package in the tree over the bound.
/// 256 KiB sits 2.2× above the largest real inline body and 14× below the one that breaks the
/// bound, so it separates the two populations that exist rather than splitting either of them.
/// A body above it travels as a referenced [`AssetDeclaration`] instead — name, media type, exact
/// size and SHA-256 of the body it replaces.
pub const DESCRIPTOR_INLINE_EXAMPLE_MAX_BYTES: usize = 256 * 1024;

/// 📦️ Moves every example body over [`DESCRIPTOR_INLINE_EXAMPLE_MAX_BYTES`] out of the manifest and
/// into `assets` as a referenced declaration, leaving the row itself (id, label, icon, dialect)
/// intact so every picker still resolves it. The declaration's media type is the owning app's own
/// `AppIo.artifact_media_type` — the example IS a document of that artifact — falling back to a
/// structured text document when no app in the package claims the example's dialect.
///
/// 🐛️ `📓️ds1-stdio-descriptor-bound.md` §9 item 5 / `📓️a3-descriptor-regeneration.md` §3: a
/// descriptor that inlines whole documents is unbounded by construction, and the first package to
/// prove it (`🧩️puzzle`) can no longer be described at all. Splitting here — inside the guest's own
/// `describe`, not in the emitter — is what keeps `descriptor_is_fresh` a byte comparison against
/// exactly what `describe_plugin()` returns.
#[doc(hidden)]
pub fn externalize_oversized_example_bodies(manifest: &mut PluginManifest, assets: &mut Vec<AssetDeclaration>) {
    let media_types: Vec<(_, MediaType)> = manifest.apps.iter().map(|app| (app.dialect.clone(), app.io.artifact_media_type)).collect();
    for example in &mut manifest.examples {
        if example.artifact_json.len() <= DESCRIPTOR_INLINE_EXAMPLE_MAX_BYTES {
            continue;
        }
        let body = std::mem::take(&mut example.artifact_json);
        let media_type = media_types.iter().find(|(dialect, _)| *dialect == example.dialect).map_or(MediaType { class: MediaClass::Text, form: MediaForm::Any }, |(_, media_type)| *media_type);
        let name = semio_framework::example_body_asset_name(&example.dialect, &example.id, ".json");
        let declaration = AssetDeclaration { name, media_type, size_bytes: body.len() as u64, sha256: semio_framework_hash::sha256_hex(body.as_bytes()) };
        if let Some(existing) = assets.iter().position(|asset| asset.name == declaration.name) {
            assets[existing] = declaration;
        } else {
            assets.push(declaration);
        }
    }
}

/// 🗂️ Whether `artifact_kind` is owned by `plugin_id` — the plugin is the second segment of the
/// `<domain>.<plugin_id>[.<suffix>]` kind coordinate, whichever domain the kind lives in.
async fn owns_artifact_kind(plugin_id: &str, artifact_kind: &str) -> bool {
    let mut segments = artifact_kind.split('.');
    segments.next().is_some() && segments.next() == Some(plugin_id)
}

/// 🗂️ Flattens every app's `AppIo.export_formats`/`import_formats` into one row per distinct format
/// kind — `ContributionSet.file_types` (`📓️design-abi.md` §3), grounded in `AppIo` (E1's own doc on
/// `manifest::FileTypeContribution`).
async fn plugin_file_types(apps: &[AppDefinition]) -> Vec<FileTypeContribution> {
    let mut rows: Vec<FileTypeContribution> = Vec::new();
    for app in apps {
        let mut kinds: std::collections::BTreeSet<&String> = std::collections::BTreeSet::new();
        kinds.extend(app.io.export_formats.iter());
        kinds.extend(app.io.import_formats.iter());
        for kind in kinds {
            let row = FileTypeContribution { format_kind: kind.clone(), media_type: app.io.artifact_media_type, imports: app.io.import_formats.contains(kind), exports: app.io.export_formats.contains(kind) };
            if !rows.contains(&row) {
                rows.push(row);
            }
        }
    }
    rows
}

/// 🗂️ Flattens every app's `panel_tabs` — `ContributionSet.panels`.
async fn plugin_panels(apps: &[AppDefinition]) -> Vec<PanelTabDefinition> {
    apps.iter().flat_map(|app| app.panel_tabs.iter().cloned()).collect()
}

/// 💡️ This plugin's frozen first-party inference roster (`owner == plugin_id`), including
/// metadata-only ActionBus cold routes that deliberately have no synchronous service facade.
async fn plugin_inference_services<PA: semio_plugin_reactor_app::PluginApp>(runtime: &semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<PA>, plugin_id: &str) -> Vec<ContributedInferenceMetadata> {
    let runtime_hosted = io::runtime_hosted_artifact_kinds();
    let bytes = crate::extension_runtime_lift::plugin_wire_list_artifact_inference_services(runtime).await.unwrap_or_default();
    std::str::from_utf8(&bytes)
        .ok()
        .and_then(|text| semio_framework_pack_json::from_json_str::<Vec<semio_plugin_plugin_program::WireArtifactInferenceMetadata>>(text, semio_framework_pack_json::JsonMemberPolicy::Reject).ok())
        .unwrap_or_default()
        .into_iter()
        .filter(|metadata| metadata.owner == plugin_id || runtime_hosted.contains(&metadata.artifact_kind))
        .map(|metadata| ContributedInferenceMetadata {
            owner: metadata.owner.clone(),
            artifact_kind: metadata.artifact_kind,
            artifact_schema: metadata.artifact_schema,
            artifact_schema_version: metadata.artifact_schema_version,
            inference_schema: metadata.inference_schema,
            inference_schema_version: metadata.inference_schema_version,
            algorithm_version: metadata.algorithm_version,
            policy_version: metadata.policy_version,
            contributor: metadata.owner,
            depends_on: Vec::new(),
            payload: metadata.payload.map(Into::into),
        })
        .collect()
}

/// 🚪️ This plugin's own registered IO routes — `ContributionSet.io_entries`/`composer_entries` — from both registries: each
/// composer row of `io::list_composer_entries()` (`writes.artifact_kind` owned by `plugin_id`) yields one
/// `IoEntryDescriptor{owner: writes, counterpart: read, direction: Import}` per read dialect (`writes` is composed FROM `reads`), and
/// each `io_mechanism` entry whose native side the plugin owns (`io_mechanism::io_native_routes()`) yields
/// `IoEntryDescriptor{owner: native, counterpart: foreign, direction}` — a serializer exports, a deserializer imports.
///
/// ⚠️ `ContributionSet.mutation_services` has NO equivalent version-tracked registry to read from:
/// the owner mutation roster (`crate::app::mutation_roster_entries`, `WireMutationRosterEntry`)
/// never carries `schema_version`/`algorithm_version` for a document app's own `SemanticMutation::
/// kinds()` rows (only the inference registry tracks versions) — `ContributedMutationMetadata`
/// requires both. Populating it would mean fabricating version numbers nothing in the codebase
/// declares, so it stays empty, the exact "not invented" discipline E1 already applied to
/// `menus`/`themes`.
async fn plugin_io_contributions(plugin_id: &str) -> (Vec<IoEntryDescriptor>, Vec<ComposerEntryDescriptor>) {
    let mut io_entries = Vec::new();
    let mut composer_entries = Vec::new();
    let runtime_hosted = io::runtime_hosted_artifact_kinds();
    for (writes, reads) in io::list_composer_entries().await.unwrap_or_default() {
        if !owns_artifact_kind(plugin_id, &writes.artifact_kind).await && !runtime_hosted.contains(&writes.artifact_kind) {
            continue;
        }
        for read in &reads {
            io_entries.push(IoEntryDescriptor { owner: writes.clone(), counterpart: read.clone(), direction: IoEntryDirection::Import });
        }
        composer_entries.push(ComposerEntryDescriptor { writes, reads });
    }
    for route in io::io_mechanism::io_native_routes() {
        if !owns_artifact_kind(plugin_id, &route.native.artifact_kind).await && !runtime_hosted.contains(&route.native.artifact_kind) {
            continue;
        }
        let direction = match route.direction {
            io::io_mechanism::IoEntryDirection::Export => IoEntryDirection::Export,
            io::io_mechanism::IoEntryDirection::Import => IoEntryDirection::Import,
        };
        let row = IoEntryDescriptor { owner: route.native, counterpart: route.foreign, direction };
        if !io_entries.contains(&row) {
            io_entries.push(row);
        }
    }
    (io_entries, composer_entries)
}

/// 🗂️ Assembles `ContributionSet` from what `manifest` and the process-global runtime registries
/// actually declare — see each field helper's own doc. `menus`/`themes` stay empty (E1's own survey,
/// unchanged); `mutation_services` stays empty (see `plugin_io_contributions`'s doc).
async fn plugin_contributions<PA: semio_plugin_reactor_app::PluginApp>(runtime: &semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<PA>, manifest: &PluginManifest) -> ContributionSet {
    let (io_entries, composer_entries) = plugin_io_contributions(&manifest.plugin_id).await;
    ContributionSet {
        commands: manifest.commands.clone(),
        menus: Vec::new(),
        file_types: plugin_file_types(&manifest.apps).await,
        panels: plugin_panels(&manifest.apps).await,
        themes: Vec::new(),
        topic_contributions: manifest.topic_contributions.clone(),
        artifact_contributions: manifest.contributions.clone(),
        inference_services: plugin_inference_services(runtime, &manifest.plugin_id).await,
        mutation_services: Vec::new(),
        io_entries,
        composer_entries,
    }
}

#[doc(hidden)]
pub fn encode_package_descriptor(descriptor: &PackageDescriptor) -> Vec<u8> {
    let value = semio_framework_value::ToValue::to_value(descriptor);
    store::pack_rt::encode_wire_value(semio_framework::CanonicalDescriptorValue::new(value).value())
}

async fn plugin_descriptor<PA: semio_plugin_reactor_app::PluginApp>(runtime: &semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<PA>) -> PackageDescriptor {
    let mut manifest = semio_plugin_runtime_instances::inst_descriptor::plugin_manifest(runtime).await;
    let extras = semio_plugin_runtime_instances::inst_descriptor::plugin_descriptor_extras(runtime).await;
    let contributions = plugin_contributions(runtime, &manifest).await;
    let mut assets = extras.assets;
    externalize_oversized_example_bodies(&mut manifest, &mut assets);
    PackageDescriptor {
        descriptor_version: 1,
        package_id: extras.package_id,
        role: PackageRole::Plugin,
        manifest,
        activation_events: extras.activation_events,
        capability_requests: extras.capability_requests,
        extension_points: extras.extension_points,
        execution: extras.execution,
        execution_protocol: ExecutionProtocol { app_channel_version: protocol::CHANNEL_VERSION },
        window_selection_receipts: extras.window_selection_receipts,
        picker_custody_receipts: extras.picker_custody_receipts,
        commit_witness_version: semio_framework::GUEST_COMMIT_WITNESS_VERSION,
        components: extras.components,
        quotas: extras.quotas,
        contributions,
        assets,
    }
}

/// 🛂️ Why a committed descriptor is not the assembled one, `None` only when both decode and re-encode to the same canonical bytes; an undecodable side is a fault, never a skipped comparison.
pub fn descriptor_freshness_fault(assembled: &[u8], committed: &[u8]) -> Option<String> {
    let canonical = |bytes: &[u8]| -> Option<Vec<u8>> {
        let descriptor: PackageDescriptor = semio_framework_value::FromValue::from_value(store::pack_rt::decode_wire_value(bytes).ok()?).ok()?;
        Some(encode_package_descriptor(&descriptor))
    };
    match (canonical(assembled), canonical(committed)) {
        (None, _) => Some("the assembled descriptor does not decode".into()),
        (_, None) => Some("the committed descriptor does not decode as the current descriptor shape, so it is stale".into()),
        (Some(assembled), Some(committed)) => (assembled != committed).then(|| "the committed descriptor differs from the assembled one, so it is stale".into()),
    }
}

/// 📰️ Refuses JSON that is not the catalog projection of the assembled descriptor.
pub fn descriptor_json_freshness_fault(assembled: &[u8], committed: &[u8]) -> Option<String> {
    let descriptor: PackageDescriptor = match store::pack_rt::decode_wire_value(assembled).ok().and_then(|value| semio_framework_value::FromValue::from_value(value).ok()) {
        Some(descriptor) => descriptor,
        None => return Some("the assembled descriptor does not decode".into()),
    };
    let value = semio_framework_value::ToValue::to_value(&descriptor);
    let json = semio_framework::CanonicalDescriptorValue::catalog_json(&value);
    (json.as_bytes() != committed).then(|| "the committed descriptor JSON differs from the assembled one, so it is stale".into())
}

#[cfg(test)]
#[path = "🧪️tests/🧭️freshness/🦀️.rs"]
mod freshness_tests;

/// 📤️ Writes the semantic pair (`🔣️.json` and `🛂️.descriptor.semio`) of an assembled descriptor under `directory`, the native counterpart of the component emitter's pair, so a descriptor can be settled without building the component for wasm.
/// @see ../🖨️describe/🛂️descriptor-emission/🦀️.rs
pub fn emit_semantic_descriptor_pair(directory: &std::path::Path, bytes: &[u8]) -> Result<(), String> {
    let value = store::pack_rt::decode_wire_value(bytes).map_err(|error| format!("decoding the descriptor: {error}"))?;
    let descriptor: PackageDescriptor = semio_framework_value::FromValue::from_value(value).map_err(|error| format!("decoding the descriptor: {error}"))?;
    let value = semio_framework_value::ToValue::to_value(&descriptor);
    let json = semio_framework::CanonicalDescriptorValue::catalog_json(&value);
    let pack = store::pack_rt::encode_wire_value(semio_framework::CanonicalDescriptorValue::new(value).value());
    std::fs::create_dir_all(directory).map_err(|error| error.to_string())?;
    std::fs::write(directory.join("🔣️.json"), json).map_err(|error| error.to_string())?;
    std::fs::write(directory.join("🛂️.descriptor.semio"), pack).map_err(|error| error.to_string())
}

/// 🔌️ Encodes the plugin's installed runtime descriptor.
pub async fn describe_plugin<PA: semio_plugin_reactor_app::PluginApp>(runtime: &semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<PA>) -> Vec<u8> {
    encode_package_descriptor(&plugin_descriptor(runtime).await)
}

/// 🧩️ Combines an extension's metadata with its installed typed application runtime.
pub async fn describe_extension_with_apps<PA: semio_plugin_reactor_app::PluginApp>(runtime: &semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<PA>) -> Vec<u8> {
    let mut descriptor = plugin_descriptor(runtime).await;
    let extension = crate::extension_runtime_lift::extension_manifest().await;
    assert_eq!(descriptor.manifest.plugin_id, extension.extension_id, "extension and app bundle identities must match");
    assert_eq!(descriptor.manifest.version, extension.version, "extension and app bundle versions must match");
    descriptor.role = PackageRole::Extension;
    descriptor.package_id = extension.package_id;
    descriptor.manifest.label = extension.label;
    descriptor.execution = extension.execution;
    for capability in extension.capabilities {
        if !descriptor.manifest.capabilities.contains(&capability) {
            descriptor.manifest.capabilities.push(capability);
        }
    }
    for dependency in extension.dependencies {
        if !descriptor.manifest.dependencies.contains(&dependency) {
            descriptor.manifest.dependencies.push(dependency);
        }
    }
    for request in extension.capability_requests {
        if !descriptor.capability_requests.contains(&request) {
            descriptor.capability_requests.push(request);
        }
    }
    for contribution in extension.topic_contributions {
        if !descriptor.manifest.topic_contributions.contains(&contribution) {
            descriptor.manifest.topic_contributions.push(contribution.clone());
        }
        if !descriptor.contributions.topic_contributions.contains(&contribution) {
            descriptor.contributions.topic_contributions.push(contribution);
        }
    }
    for contribution in extension.contributions {
        if !descriptor.manifest.contributions.contains(&contribution) {
            descriptor.manifest.contributions.push(contribution.clone());
        }
        if !descriptor.contributions.artifact_contributions.contains(&contribution) {
            descriptor.contributions.artifact_contributions.push(contribution);
        }
    }
    encode_package_descriptor(&descriptor)
}

/// 🧩️ E1-describe: the `extension_exports!` counterpart of `describe_plugin` — added alongside it
/// (this file's own owner packet, per its header doc) so `descriptor_is_fresh()` has something to
/// call for an extension crate too, not just a plugin one. `ExtensionManifest`'s fields (guest-side,
/// `🔌️plugin/🦀️.rs`) map field-for-field onto `PluginManifest` (`extension_id` ->
/// `plugin_id`; no `apps`/`examples`/`commands`/`artifact_kinds` — an extension has none of those).
/// E2-builder-descriptor: `execution`/`capability_requests` now come straight off `ExtensionManifest`
/// (`ExtensionBundle::mode(..)`/`.requests(..)`) — no side channel needed here, unlike
/// `describe_plugin`, because `ExtensionManifest` itself lives inside `plugin_runtime`, E2's own
/// owned region, so it could just gain the fields directly. `extension_points`/`activation_events`
/// stay empty: extension points are published BY host plugins (`PluginBuilder::extension_point`),
/// never by the extension attaching to one; an extension's own activation is entirely driven by the
/// host's `ExtensionPointDeclaration.activation`, not a declaration of its own.
pub async fn describe_extension() -> Vec<u8> {
    let extension = crate::extension_runtime_lift::extension_manifest().await;
    let package_id = extension.package_id.clone();
    let manifest = PluginManifest {
        child_slots: Vec::new(),
        plugin_id: extension.extension_id,
        label: extension.label,
        version: extension.version,
        apps: Vec::new(),
        examples: Vec::new(),
        capabilities: extension.capabilities,
        topic_contributions: extension.topic_contributions.clone(),
        commands: Vec::new(),
        artifact_kinds: Vec::new(),
        hosted_artifact_kinds: Vec::new(), action_sets: Vec::new(),
        dependencies: extension.dependencies,
        contributions: extension.contributions.clone(),
    };
    let contributions = ContributionSet {
        commands: Vec::new(),
        menus: Vec::new(),
        file_types: Vec::new(),
        panels: Vec::new(),
        themes: Vec::new(),
        topic_contributions: extension.topic_contributions,
        artifact_contributions: extension.contributions,
        inference_services: Vec::new(),
        mutation_services: Vec::new(),
        io_entries: Vec::new(),
        composer_entries: Vec::new(),
    };
    let descriptor = PackageDescriptor {
        descriptor_version: 1,
        package_id,
        role: PackageRole::Extension,
        manifest,
        activation_events: Vec::new(),
        capability_requests: extension.capability_requests,
        extension_points: Vec::new(),
        execution: extension.execution,
        execution_protocol: ExecutionProtocol { app_channel_version: protocol::CHANNEL_VERSION },
        window_selection_receipts: Vec::new(),
        picker_custody_receipts: Vec::new(),
        commit_witness_version: None,
        components: Vec::new(),
        quotas: kernel::QuotaSchema::default(),
        contributions,
        assets: Vec::new(),
    };
    encode_package_descriptor(&descriptor)
}


