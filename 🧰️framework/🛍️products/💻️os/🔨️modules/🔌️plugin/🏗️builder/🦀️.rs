//! 🏗️ Typestate `PluginBuilder` — missing label/version is a compile error.

extern crate semio_os_kernel as protocol;
use semio_plugin_app_builder::App;
use semio_plugin_registration::{PluginDescriptorRegistration, PluginDescriptorParts};
use semio_plugin_decl_app::ArtifactApp;
use semio_plugin_reactor_app::PluginApp;
use semio_plugin_decl_registry::artifact_registration::ArtifactContribution;
use semio_plugin_decl_registry::{ArtifactDeclaration, FlowExtensionDeclaration, HostMediaHandlerDeclaration};
use semio_plugin_identity::ArtifactDefinitionRegistry;
use semio_plugin_ownership::sdk_fault::PluginAssemblyError;
use semio_plugin_decl_registry::ArtifactInferenceServiceMetadata;
use semio_plugin_plugin_program::{Plugin, PluginCommandHandler};
use semio_framework::kernel::{ActivationEvent, CapabilityRequest, CapabilityRequirement, QuotaSchema};
use semio_framework::{AssetDeclaration, CommandDefinition, ExecutionMode, ExtensionPointDeclaration};
use std::collections::{BTreeMap, BTreeSet};
use std::marker::PhantomData;
pub use semio_ui_locale::LocalizedLabel;


/// 🏷️ Builder has plugin id only — next call must be `.label(...)`.
pub struct NeedsLabel;
/// 🏷️ Builder has id + label — next call must be `.version(...)`.
pub struct NeedsVersion;
/// ✅️ Builder has id + label + version — ready for apps, capabilities, and typed assembly.
pub struct Ready;

/// 🏗️ Fluent plugin constructor with typestate gates for identity fields.
/// 🗃️ sdk-dedyn (O1/§1.5): generic over the per-plugin app enum `PA: PluginApp` — replaces
/// `Box<dyn Fn() -> Box<dyn PluginApp> + Send>`'s capturing closures throughout with the same
/// `AppFactory<PA>` (definition + bare fn pointer) shape `crate::declarations::SurfaceDeclaration`
/// already uses (see that struct's doc for why a bare, non-capturing `fn` cannot close over `def`).
pub struct PluginBuilder<State, PA: PluginApp = semio_plugin_reactor_app::NoPluginApp> {
    pub plugin_id: String,
    tags: Vec<String>,
    pub package_id: Option<String>,
    pub label: Option<LocalizedLabel>,
    pub version: Option<String>,
    artifacts: Vec<ArtifactDeclaration>,
    /// 🏠️ Declarations of kinds another package owns, hosted in this plugin's guest — see [`Self::host_artifact`].
    hosted_artifacts: Vec<ArtifactDeclaration>,
    /// 📚️ Shared schema documents of a plugin submodule — see [`Self::schema_documents`].
    pub schema_documents: Vec<(String, ::semio_framework_schema_registry::ScopeSchemaExports)>,
    pub artifact_definitions: Vec<semio_plugin_identity::ArtifactDefinition>,
    pub capabilities: Vec<CapabilityRequirement>,
    pub commands: Vec<(CommandDefinition, PluginCommandHandler)>,
    /// 💼️ MICROKERNEL-POOLED-ACTOR-PLUGIN-RUNTIME (terra-jobs-runtime, design-abi.md §4/§6) —
    /// `.job(kind, factory)` declarations, folded into
    /// `⚛️reactor/💼️jobs::register_bounded_job_kind` at the end of `try_build()` ("registered on
    /// bundle install like other builder registrations" per this packet's brief) rather than stored
    /// on `Plugin` itself — the job registry is a thread-local keyed by `kind`, not a
    /// `Plugin`-scoped table, since `step_job`/`start_job` never carry a plugin id to look one up
    /// by.
    pub jobs: Vec<(&'static str, semio_plugin_reactor_jobs::BoundedJobFactory)>,
    /// 🧭️ Metadata-only routes whose executable is an ActionBus-owned cold job rather than a
    /// synchronous `ArtifactInferenceService` facade.
    pub routed_inferences: Vec<ArtifactInferenceServiceMetadata>,
    pub artifact_kinds: Vec<semio_framework::ArtifactKindSpec>,
    pub host_media_handlers: Vec<HostMediaHandlerDeclaration>,
    pub flow_extensions: Vec<FlowExtensionDeclaration>,
    pub foreign_document_codecs: Vec<semio_plugin_decl_registry::DocumentCodecSpec>,
    /// 🔗️ Direct plugin dependencies — contract freeze §3/§4; gate-checked in `try_build` via
    /// `crate::app::register_contributions`.
    pub dependencies: Vec<semio_framework::PluginDependency>,
    /// 🗂️ Contributions onto artifact kinds owned by a dependency — resolved against `plugin_id` in
    /// `try_build`, once it is known to be final.
    pub contributions: Vec<ArtifactContribution>,
    pub topic_contributions: Vec<semio_framework::TopicContribution>,
    /// 🧺️ Action tables declared once for the apps that share them — see [`Self::action_set`].
    action_sets: Vec<(&'static str, fn(&semio_framework::AppDefinition) -> bool)>,
    /// 📖️ One non-capturing `(artifact_schema, kinds)` provider per `.document_app_mutation_roster::
    /// <A>()`/`.viewer_mutation_roster::<V>()`/`.editor_mutation_roster::<E>()` call — committed into
    /// the process-wide owner mutation roster by `try_build`.
    owner_mutation_rosters: Vec<semio_plugin_store_lifecycle::store_lifecycle::OwnerMutationRoster>,
    pub app_defs: Vec<(App, semio_plugin_decl_registry::plugin_program::AppFactory<PA>)>,
    pub app_schema_descriptors: Vec<fn() -> Option<::semio_framework_schema_registry::AppSchemaDescriptor>>,
    document_app_ids: Vec<String>,
    /// 🌳️ Ticket 26/08/17/CLEAN-ARTIFACT-STANDARD-SUBSET-MECHANISM W1-C — the new declaration tree,
    /// walked by `.declare_artifact(...)`/`try_build()` alongside (never instead of) `artifacts`
    /// above, which stays bound to the OLD `ArtifactDeclaration` type (debt D1).
    declared_artifacts: Vec<semio_plugin_decl_registry::declarations::ArtifactDeclaration<PA>>,
    /// 🚀️ Ticket 26/08/17/MICROKERNEL-POOLED-ACTOR-PLUGIN-RUNTIME E2 (`📓️design-abi.md` §3) —
    /// `.activation(..)`/`.extension_point(..)`/`.requests(..)`/`.quota(..)`/`.execution(..)`/
    /// `.asset(..)`'s own storage, installed into `plugin_runtime::PluginDescriptorExtras` at the
    /// end of `try_build()` for `describe::describe_plugin()` to read — see that install call's own
    /// doc for why this is a side channel rather than new `Plugin`/`PluginManifest` fields.
    descriptor: PluginDescriptorRegistration,
    _state: PhantomData<State>,
}

/// 🧳️ The plugin-independent half of one typed editor or viewer registration: the stamped definition, its examples, the document schema, the codec table and the app-schema provider. It names no plugin app enum, so the crate that owns the app compiles it once and the plugin crate only adds its factory through [`PluginBuilder::registered`].
pub struct AppRegistration {
    definition: semio_framework::AppDefinition,
    examples: Vec<semio_plugin_app_builder::ExampleSource>,
    document_schema: &'static str,
    codec: semio_plugin_decl_surface::ArtifactCodecTableV1,
    app_schema: fn() -> Option<::semio_framework_schema_registry::AppSchemaDescriptor>,
    writable: bool,
}

/// ✏️ Registers the typed editor `E`: examples are `E::examples()`, the artefact's own catalogue; `io.artifact_schema` is stamped only when the app left it empty; the document store attaches both Read and Write (contract §2.3 clause 4).
pub fn editor_registration<E: semio_plugin_decl_surface::ArtifactEditor>(mut def: semio_framework::AppDefinition) -> AppRegistration {
    fn app_schema<E: semio_plugin_decl_surface::ArtifactEditor>() -> Option<::semio_framework_schema_registry::AppSchemaDescriptor> {
        E::app_schema()
    }
    if def.io.artifact_schema.is_empty() {
        def.io.artifact_schema = E::DOCUMENT_SCHEMA.to_string();
    }
    if let Some(codec) = E::natural_file_codec() {
        semio_plugin_decl_app::mount_natural_file_commands(&mut def, codec);
    }
    semio_plugin_decl_registry::declarations::stamp_fault_notices::<semio_plugin_decl_surface::EditorApp<E>>(&mut def);
    semio_plugin_decl_registry::declarations::stamp_app_contracts::<semio_plugin_decl_surface::EditorApp<E>>(&mut def);
    AppRegistration { definition: def, examples: E::examples(), document_schema: E::DOCUMENT_SCHEMA, codec: semio_plugin_decl_surface::artifact_codec_table::<semio_plugin_decl_surface::EditorApp<E>>(), app_schema: app_schema::<E>, writable: true }
}

/// 👁️ Registers the typed viewer `V`: `io.artifact_schema` is stamped only when the app left it empty; the document store attaches Read only (contract §2.3 clause 4).
pub fn viewer_registration<V: semio_plugin_decl_surface::ArtifactViewer>(mut def: semio_framework::AppDefinition) -> AppRegistration {
    fn app_schema<V: semio_plugin_decl_surface::ArtifactViewer>() -> Option<::semio_framework_schema_registry::AppSchemaDescriptor> {
        V::app_schema()
    }
    if def.io.artifact_schema.is_empty() {
        def.io.artifact_schema = V::DOCUMENT_SCHEMA.to_string();
    }
    semio_plugin_decl_registry::declarations::stamp_fault_notices::<semio_plugin_decl_surface::ViewerApp<V>>(&mut def);
    semio_plugin_decl_registry::declarations::stamp_app_contracts::<semio_plugin_decl_surface::ViewerApp<V>>(&mut def);
    AppRegistration { definition: def, examples: Vec::new(), document_schema: V::DOCUMENT_SCHEMA, codec: semio_plugin_decl_surface::artifact_codec_table::<semio_plugin_decl_surface::ViewerApp<V>>(), app_schema: app_schema::<V>, writable: false }
}

/// 🏭️ A marker that builds the instances of one closed app type `App`: its crate implements it with [`editor_instance`] or [`viewer_instance`], so the instance runtime of that app is compiled there, apart from the plugin crate and the app's dispatch crate.
pub trait AppCreate {
    type App;
    fn create(def: &semio_framework::AppDefinition, actor: protocol::ActorId, mounted_policy: semio_plugin_mounted_owner::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault>;
}

/// ✏️ Builds the instance of the typed editor `E` as the closed app `A`.
///
/// 🚫️async: E4 fn-pointer slot — see `document_app`'s `factory` doc.
pub fn editor_instance<E: semio_plugin_decl_surface::ArtifactEditor, A: PluginApp + From<semio_plugin_instance_app::VcsArtifactApp<semio_plugin_decl_surface::EditorApp<E>, E::Members>>>(def: &semio_framework::AppDefinition, actor: protocol::ActorId, mounted_policy: semio_plugin_mounted_owner::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<A, semio_framework::Fault> {
    let mut instance = ::semio_framework_async::poll::resolve_ready(semio_plugin_instance_app::VcsArtifactApp::<semio_plugin_decl_surface::EditorApp<E>, E::Members>::with_registry(semio_plugin_decl_surface::EditorApp::<E>::default(), semio_plugin_window_kits::AppActionRegistry::from_definition(def), actor, mounted_policy, identity))?;
    instance.ingest.local_member_genesis = E::local_member_genesis();
    Ok(A::from(instance))
}

/// 👁️ Builds the instance of the typed viewer `V` as the closed app `A`.
///
/// 🚫️async: E4 fn-pointer slot — see `document_app`'s `factory` doc.
pub fn viewer_instance<V: semio_plugin_decl_surface::ArtifactViewer, A: PluginApp + From<semio_plugin_instance_app::VcsArtifactApp<semio_plugin_decl_surface::ViewerApp<V>, V::Members>>>(def: &semio_framework::AppDefinition, actor: protocol::ActorId, mounted_policy: semio_plugin_mounted_owner::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<A, semio_framework::Fault> {
    let mut instance = ::semio_framework_async::poll::resolve_ready(semio_plugin_instance_app::VcsArtifactApp::<semio_plugin_decl_surface::ViewerApp<V>, V::Members>::with_registry(semio_plugin_decl_surface::ViewerApp::<V>::default(), semio_plugin_window_kits::AppActionRegistry::from_definition(def), actor, mounted_policy, identity))?;
    instance.ingest.local_member_genesis = V::local_member_genesis();
    Ok(A::from(instance))
}

impl<PA: PluginApp> PluginBuilder<NeedsLabel, PA> {
    /// 🪪 Starts a plugin builder from a stable plugin id.
    pub fn new(plugin_id: impl Into<String>) -> Self {
        Self {
            plugin_id: plugin_id.into(),
            tags: Vec::new(),
            package_id: None,
            label: None,
            version: None,
            artifacts: Vec::new(),
            hosted_artifacts: Vec::new(),
            schema_documents: Vec::new(),
            artifact_definitions: Vec::new(),
            capabilities: Vec::new(),
            commands: Vec::new(),
            jobs: Vec::new(),
            routed_inferences: Vec::new(),
            artifact_kinds: Vec::new(),
            host_media_handlers: Vec::new(),
            flow_extensions: Vec::new(),
            foreign_document_codecs: Vec::new(),
            dependencies: Vec::new(),
            contributions: Vec::new(),
            topic_contributions: Vec::new(),
            action_sets: Vec::new(),
            owner_mutation_rosters: Vec::new(),
            app_defs: Vec::new(),
            app_schema_descriptors: Vec::new(),
            document_app_ids: Vec::new(),
            declared_artifacts: Vec::new(),
            descriptor: PluginDescriptorRegistration::default(),
            _state: PhantomData,
        }
    }

    /// 🏷️ Sets the plugin label in every terminology and locale — no default language.
    pub fn label(self, label: LocalizedLabel) -> PluginBuilder<NeedsVersion, PA> {
        PluginBuilder {
            plugin_id: self.plugin_id,
            tags: self.tags,
            package_id: self.package_id,
            label: Some(label),
            version: None,
            artifacts: self.artifacts,
            hosted_artifacts: self.hosted_artifacts,
            schema_documents: self.schema_documents,
            artifact_definitions: self.artifact_definitions,
            capabilities: self.capabilities,
            commands: self.commands,
            jobs: self.jobs,
            routed_inferences: self.routed_inferences,
            artifact_kinds: self.artifact_kinds,
            host_media_handlers: self.host_media_handlers,
            flow_extensions: self.flow_extensions,
            foreign_document_codecs: self.foreign_document_codecs,
            dependencies: self.dependencies,
            contributions: self.contributions,
            topic_contributions: self.topic_contributions,
            action_sets: self.action_sets,
            owner_mutation_rosters: self.owner_mutation_rosters,
            app_defs: self.app_defs,
            app_schema_descriptors: self.app_schema_descriptors,
            document_app_ids: self.document_app_ids,
            declared_artifacts: self.declared_artifacts,
            descriptor: self.descriptor,
            _state: PhantomData,
        }
    }
}

impl<PA: PluginApp> PluginBuilder<NeedsVersion, PA> {
    /// 🏷️ Sets the plugin version string.
    pub fn version(self, version: impl Into<String>) -> PluginBuilder<Ready, PA> {
        PluginBuilder {
            plugin_id: self.plugin_id,
            tags: self.tags,
            package_id: self.package_id,
            label: self.label,
            version: Some(version.into()),
            artifacts: self.artifacts,
            hosted_artifacts: self.hosted_artifacts,
            schema_documents: self.schema_documents,
            artifact_definitions: self.artifact_definitions,
            capabilities: self.capabilities,
            commands: self.commands,
            jobs: self.jobs,
            routed_inferences: self.routed_inferences,
            artifact_kinds: self.artifact_kinds,
            host_media_handlers: self.host_media_handlers,
            flow_extensions: self.flow_extensions,
            foreign_document_codecs: self.foreign_document_codecs,
            dependencies: self.dependencies,
            contributions: self.contributions,
            topic_contributions: self.topic_contributions,
            action_sets: self.action_sets,
            owner_mutation_rosters: self.owner_mutation_rosters,
            app_defs: self.app_defs,
            app_schema_descriptors: self.app_schema_descriptors,
            document_app_ids: self.document_app_ids,
            declared_artifacts: self.declared_artifacts,
            descriptor: self.descriptor,
            _state: PhantomData,
        }
    }
}

impl<PA: PluginApp> PluginBuilder<Ready, PA> {
    /// 📱️ Registers the plugin's shell hooks (layout from the device, keys before the shell defaults, accessible names) process-wide under this plugin's id, so a shell that opens one of its apps consults them.
    pub fn shell_hooks(self, hooks: std::sync::Arc<dyn semio_framework::PluginShellHooks>) -> Self {
        semio_framework::register_shell_hooks(self.plugin_id.clone(), hooks);
        self
    }

    /// 🔖️ Replaces the stable group tags emitted with this plugin's manifest.
    pub fn tags(mut self, tags: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.tags = tags.into_iter().map(Into::into).collect();
        self
    }

    /// 📦️ Declares the canonical component package identity emitted by `describe()`.
    pub fn package_id(mut self, package_id: impl Into<String>) -> Self {
        self.package_id = Some(package_id.into());
        self
    }

    /// 🗿️ Declares one artifact this plugin owns. Repeatable. `try_build()` walks every
    /// declared artifact in a fixed deterministic order and validates that it owns everything it
    /// declares — see `ArtifactDeclaration::preflight`.
    pub fn artifact(mut self, declaration: ArtifactDeclaration) -> Self {
        self.artifacts.push(declaration);
        self
    }

    /// 🏠️ Hosts the runtime of one artifact kind another package owns, so this package's own guest opens, edits,
    /// imports and exports it: the owner's document schemas, inference descriptors, document codecs, composers, formats,
    /// subset validators and dialect migrations commit into this guest's registries exactly as the owner's assembly
    /// commits them (identical rows are tolerated, a conflicting row is fatal). Hosting is not owning: the kind's owner is a
    /// direct dependency, its definition is never registered here, its inference services stay listed by the owner alone, and
    /// `describe` lists composers only for kinds this plugin's id owns and codec rows only for kinds this plugin's apps open
    /// — no descriptor or hub catalog row moves. Repeatable, once per kind. See ticket
    /// `26/09/23/END-TO-END-OS-HUB-COLLABORATION-MCP` `📓️wp-lb2.md` (p9).
    pub fn host_artifact(mut self, declaration: ArtifactDeclaration) -> Self {
        self.hosted_artifacts.push(declaration);
        self
    }

    /// 🏘️ Hosts the complete runtime of a kind whose owner assembles its definition alone: exactly [`Self::host_artifact`], and
    /// this guest is the kind's only runtime, so `describe` lists the composer and inference rows of the kind in this
    /// plugin's descriptor, where the owner no longer can. Repeatable, once per kind.
    pub fn runtime_host_artifact(mut self, declaration: ArtifactDeclaration) -> Self {
        semio_os_kernel::io::register_runtime_hosted_artifact_kind(declaration.definition().identity().as_str());
        self.hosted_artifacts.push(declaration);
        self
    }

    /// 📚️ Declares the shared schema documents of a plugin submodule (`s.<plugin>.<submodule>`, e.g. `s.stdio.registry`) —
    /// contracts several artifacts `$ref` that no single artifact owns — committed into the OS-wide export registry with
    /// the other catalogs, so the runtime input reader (`registered_input_schema_document`) resolves them. The owning
    /// plugin is declared explicitly as this one or a direct dependency whose artifacts this guest hosts (`host_artifact`); identical rows are
    /// tolerated, a conflicting row is fatal. Repeatable.
    pub fn schema_documents(mut self, owner_plugin_id: impl Into<String>, documents: ::semio_framework_schema_registry::ScopeSchemaExports) -> Self {
        self.schema_documents.push((owner_plugin_id.into(), documents));
        self
    }

    /// 🧾️ Registers one definition-only artifact through the same typed preflight registry.
    pub fn artifact_definition(mut self, definition: semio_plugin_identity::ArtifactDefinition) -> Self {
        self.artifact_definitions.push(definition);
        self
    }

    /// 🌳️ Declares one artifact through the NEW declaration tree (ticket 26/08/17/CLEAN-ARTIFACT-
    /// STANDARD-SUBSET-MECHANISM, design.md §2). Sibling of `.artifact(...)` above (bound to the OLD
    /// `ArtifactDeclaration`, debt D1) — a distinct method name because Rust has no overloading and
    /// both types share the bare name `ArtifactDeclaration` at their own module scope. `try_build()`
    /// walks every declared tree and registers it atomically (preflight across every channel, then
    /// commit), additive alongside every old registration path — see `crate::declarations`.
    pub fn declare_artifact(mut self, declaration: semio_plugin_decl_registry::declarations::ArtifactDeclaration<PA>) -> Self {
        self.declared_artifacts.push(declaration);
        self
    }

    /// 🔒️ Declares a capability requirement.
    pub fn capability(mut self, capability: CapabilityRequirement) -> Self {
        if !self.capabilities.contains(&capability) {
            self.capabilities.push(capability);
        }
        self
    }

    /// 🎲️ Declares local backbone read+write at plugin scope.
    pub fn local_backbone_storage(self) -> Self {
        use semio_framework::kernel::{ArtifactKind, Rights, Scope};
        self.capability(CapabilityRequirement { artifact: ArtifactKind::Backbone, rights: Rights::Read, scope: Scope::Plugin }).capability(CapabilityRequirement { artifact: ArtifactKind::Backbone, rights: Rights::Write, scope: Scope::Plugin })
    }

    /// 🎮️ Declares a plugin-owned command and its program-level handler.
    pub fn plugin_command(mut self, command: CommandDefinition, handler: PluginCommandHandler) -> Self {
        self.commands.push((command, handler));
        self
    }

    /// 💼️ MICROKERNEL-POOLED-ACTOR-PLUGIN-RUNTIME (terra-jobs-runtime, design-abi.md §4/§6) —
    /// declares one cold job kind this plugin authors as an explicit bounded state machine,
    /// resolved by `⚛️reactor/💼️jobs::start_job` through the SAME `kind` string a `spawn-job`
    /// effect names. `try_build()` folds every declared entry into
    /// `⚛️reactor/💼️jobs::register_bounded_job_kind` at bundle-install time — see that field's own
    /// doc comment for why the registry lives there rather than on `Plugin`.
    pub fn job(mut self, kind: &'static str, factory: semio_plugin_reactor_jobs::BoundedJobFactory) -> Self {
        self.jobs.push((kind, factory));
        self
    }

    /// 🧭️ Advertises one inference implemented by the exact `semio.infer/<schema>` cold-job
    /// route without manufacturing a second synchronous executable.
    pub fn routed_inference(mut self, metadata: ArtifactInferenceServiceMetadata) -> Self {
        self.routed_inferences.push(metadata);
        self
    }

    /// 🧺️ Declares an action table for the apps `member` accepts: once every app is registered, the rows all members declare identically move out of their rosters into one table the descriptor stores once (`PluginManifest::share_actions`). Sets are formed in declaration order, so declare the widest first; ids are unique. Apps still declare their rows through their own builders, and their runtime definitions keep them.
    pub fn action_set(mut self, id: &'static str, member: fn(&semio_framework::AppDefinition) -> bool) -> Self {
        self.action_sets.push((id, member));
        self
    }

    /// 🗂️ Declares one plugin-level artifact kind for library (zero-app) plugins. Repeatable.
    pub fn artifact_kind(mut self, spec: semio_framework::ArtifactKindSpec) -> Self {
        self.artifact_kinds.push(spec);
        self
    }

    /// 🧭️ Declares an owned OS-media bridge or export renderer as frozen runtime authority.
    pub fn host_media_handler(mut self, declaration: HostMediaHandlerDeclaration) -> Self {
        self.host_media_handlers.push(declaration);
        self
    }

    /// 🌊️ Declares one immutable `flow.extension` executable descriptor for runtime catalogue merging.
    pub fn flow_extension(mut self, declaration: FlowExtensionDeclaration) -> Self {
        self.flow_extensions.push(declaration);
        self
    }

    /// 🗂️ Declares an app-owned codec under a foreign document schema for the aggregate codec commit.
    pub fn foreign_document_codec<A: ArtifactApp>(mut self, schema: impl Into<String>) -> Self
    where
        A::Mutation: Sync,
    {
        self.foreign_document_codecs.push(semio_plugin_decl_registry::DocumentCodecSpec::foreign::<A>(schema));
        self
    }

    /// 🔗️ Declares a direct plugin dependency this plugin requires to load, pinned exactly (`semio_framework::tree_pin!()`
    /// for a plugin of the same tree) — contract freeze §3/§4.
    /// Repeatable; order matters only for extensions (`ExtensionBundle::extends` must equal
    /// `dependencies[0].plugin_id`), which plain plugins have no equivalent constraint for.
    pub fn depends_on(mut self, plugin_id: impl Into<String>, version: semio_framework::VersionPin) -> Self {
        self.dependencies.push(semio_framework::PluginDependency::new(plugin_id, version));
        self
    }

    /// ⏳️ Declares a dependency this plugin also runs without: it is loaded when something asks for it.
    pub fn depends_on_demand(mut self, plugin_id: impl Into<String>, version: semio_framework::VersionPin) -> Self {
        self.dependencies.push(semio_framework::PluginDependency::on_demand(plugin_id, version));
        self
    }

    /// 🗂️ Declares one contribution of mutations/inferences onto an artifact kind owned by a
    /// dependency. Resolved against this plugin's own id and gate-checked (contract freeze §4) at
    /// `try_build()`, once every declared dependency is final.
    pub fn contributes(mut self, contribution: ArtifactContribution) -> Self {
        self.contributions.push(contribution);
        self
    }

    /// 📇️ Retains domain-owned metadata in the final manifest before assembly completes.
    pub fn contributes_topic(mut self, contribution: semio_framework::TopicContribution) -> Self {
        self.topic_contributions.push(contribution);
        self
    }

    /// 🧬️ Declares a typed document app factory and app-schema descriptor for transactional assembly.
    /// No `SemanticMutation` bound here — `ArtifactApp` itself only requires plain `protocol::
    /// Mutation` (mirrors `.editor()`/`.viewer()`, ticket 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-
    /// SUBSET contract §2.2). A framework-owned document app (e.g. a workflow-backed studio) may have
    /// a `Mutation` type with no `SemanticMutation` impl at all; `document_app` still registers and
    /// routes it. See `document_app_mutation_roster` for the separate opt-in `contributor.list-
    /// artifact-mutations` capability (ticket 26/08/16/HUB-SPACES-LIVE-PRESENCE-AND-COLLABORATIVE-
    /// STUDIOS, lane 2-0 — the bound was blocking every non-`SemanticMutation` document app, e.g.
    /// `semio-s-plugin-space`'s `SpaceApp`/`WorkflowMutation` and `semio-s-plugin-playbook-procedural`'s
    /// `ModuleApp`/`ModulePayloadMutation`, from linking at all).
    ///
    /// 🚫️async: E4 fn-pointer slot
    ///
    /// 🚫️async: E4 fn-pointer slot — bare, non-capturing (see `PluginBuilder`'s own doc); rebuilds
    /// the registry from `def` inside the fn body instead of capturing it, same trick
    /// `crate::declarations::editor_surface`'s inner `factory` uses.
    pub fn document_app<A: ArtifactApp>(mut self, app: App) -> Self
    where
        PA: From<semio_plugin_instance_app::VcsArtifactApp<A>>,
    {
        fn app_schema<A: ArtifactApp>() -> Option<::semio_framework_schema_registry::AppSchemaDescriptor> {
            ::semio_framework_async::poll::resolve_ready(A::app_schema())
        }
        fn factory<A: ArtifactApp, PA: PluginApp + From<semio_plugin_instance_app::VcsArtifactApp<A>>>(def: &semio_framework::AppDefinition, actor: protocol::ActorId, mounted_policy: semio_plugin_mounted_owner::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<PA, semio_framework::Fault> {
            ::semio_framework_async::poll::resolve_ready(semio_plugin_instance_app::VcsArtifactApp::with_registry(A::default(), semio_plugin_window_kits::AppActionRegistry::from_definition(def), actor, mounted_policy, identity)).map(PA::from)
        }
        let mut app = app;
        semio_plugin_decl_registry::declarations::stamp_fault_notices::<A>(&mut app.definition);
        semio_plugin_decl_registry::declarations::stamp_app_contracts::<A>(&mut app.definition);
        let definition = app.definition.clone();
        self.document_app_ids.push(definition.id.clone());
        self.app_defs.push((app, semio_plugin_decl_registry::plugin_program::AppFactory { definition:definition.into(),registration:None,original_factory:None, create: Some(factory::<A, PA>), document_schema: A::DOCUMENT_SCHEMA, codec: semio_plugin_decl_surface::artifact_codec_table::<A>() }));
        self.app_schema_descriptors.push(app_schema::<A>);
        self
    }

    /// 🗂️ Opt-in: registers `A`'s owner-mutation roster with `contributor.list-artifact-mutations`
    /// (the "owner half", `crate::app::commit_owner_mutation_roster`) — see `viewer_mutation_roster`/
    /// `editor_mutation_roster`. Requires `A::Mutation: SemanticMutation<A::Snapshot>`. Chain right
    /// after `.document_app::<A>(app)` for a document app whose `Mutation` already derives it; skip
    /// it for the rest — they still register and route through `.document_app::<A>(app)` alone, they
    /// just do not contribute a roster row.
    ///
    /// 📖️ Non-capturing thunk pairing `A::DOCUMENT_SCHEMA` with its `SemanticMutation::kinds()`
    /// table — `try_build()` commits these into the process-wide owner mutation roster
    /// (`crate::app::commit_owner_mutation_roster`), the "owner half" of
    /// `contributor.list-artifact-mutations`.
    /// 🚫️async: E4 fn-pointer slot — `owner_mutation_rosters: Vec<fn() -> ...>` is a bare fn
    /// pointer table; `kinds()` is a pure static-table accessor.
    pub fn document_app_mutation_roster<A: ArtifactApp>(mut self) -> Self
    where
        A::Mutation: protocol::SemanticMutation<A::Snapshot>,
    {
        fn owner_mutation_roster<A: ArtifactApp>() -> (&'static str, &'static [protocol::SemanticDescriptor], &'static [&'static str])
        where
            A::Mutation: protocol::SemanticMutation<A::Snapshot>,
        {
            (A::DOCUMENT_SCHEMA, <A::Mutation as protocol::SemanticMutation<A::Snapshot>>::kinds(), <A::Mutation as protocol::Mutation<A::Snapshot>>::INPUT_SCHEMAS)
        }
        self.owner_mutation_rosters.push(owner_mutation_roster::<A>);
        self
    }

    /// 👁️ Declares a typed viewer app factory (read-only surface) — the `ArtifactViewer` twin of
    /// `document_app` (ticket 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.4/§2.6).
    /// `def` is `Viewer::builder(V::DIALECT)...build_definition()` — already carries the derived id,
    /// `role`, and `dialect`. No `SemanticMutation` bound here — `ArtifactViewer` itself only
    /// requires plain `protocol::Mutation` (contract §2.2, decode-only); a surface always registers
    /// and routes regardless of what `V::Mutation` is. See `viewer_mutation_roster` for the separate
    /// opt-in `contributor.list-artifact-mutations` capability (ticket 26/08/16/ARTIFACT-VIEWERS-
    /// AND-EDITORS-PER-SUBSET report `📓️w2-sdk2-report.md`).
    ///
    /// 🚫️async: E4 fn-pointer slot
    ///
    /// 🚫️async: E4 fn-pointer slot — see `document_app`'s `factory` doc.
    ///
    /// 🎯️ C8.2 — schema-first: `io.artifact_schema` names the schema this surface opens without
    /// relying on the `artifact_kinds[0].schema` convention. Stamped only when the app left it
    /// empty, so an app that already set a different `io.artifact_schema` keeps its own choice.
    ///
    /// 🔒️ Contract §2.3 clause 4 — a viewer's document store attaches Read only, never Write.
    pub fn viewer<V>(self, def: semio_framework::AppDefinition) -> Self
    where
        V: semio_plugin_decl_surface::ArtifactViewer,
        PA: From<semio_plugin_instance_app::VcsArtifactApp<semio_plugin_decl_surface::ViewerApp<V>, V::Members>>,
    {
        self.push_app(viewer_registration::<V>(def), viewer_instance::<V, PA>)
    }

    /// 🗂️ Opt-in: registers `V`'s owner-mutation roster with `contributor.list-artifact-mutations`
    /// (the "owner half", `crate::app::commit_owner_mutation_roster`). Requires
    /// `V::Mutation: SemanticMutation<V::Snapshot>` — implemented only by `#[derive(Mutations)]`,
    /// not yet every dispatch enum. Chain right after `.viewer::<V>(def)` for a subset whose
    /// `Mutation` already derives it; skip it for the rest — they still register and route through
    /// `.viewer::<V>(def)` alone, they just do not contribute a roster row.
    ///
    /// 🚫️async: E4 fn-pointer slot — see `document_app`'s `owner_mutation_roster` doc.
    pub fn viewer_mutation_roster<V: semio_plugin_decl_surface::ArtifactViewer>(mut self) -> Self
    where
        V::Mutation: protocol::SemanticMutation<V::Snapshot>,
    {
        fn owner_mutation_roster<V: semio_plugin_decl_surface::ArtifactViewer>() -> (&'static str, &'static [protocol::SemanticDescriptor], &'static [&'static str])
        where
            V::Mutation: protocol::SemanticMutation<V::Snapshot>,
        {
            (V::DOCUMENT_SCHEMA, <V::Mutation as protocol::SemanticMutation<V::Snapshot>>::kinds(), <V::Mutation as protocol::Mutation<V::Snapshot>>::INPUT_SCHEMAS)
        }
        self.owner_mutation_rosters.push(owner_mutation_roster::<V>);
        self
    }

    /// ✏️ Declares a typed editor app factory (mutation-capable surface) — the `ArtifactEditor` twin
    /// of `document_app`. `def` is `Editor::builder(E::DIALECT)...build_definition()`. No
    /// `SemanticMutation` bound — see `viewer` above and `editor_mutation_roster` below. Examples are
    /// `E::examples()`, the artefact's own catalogue: each becomes an `ExampleDefinition` stamped
    /// with this surface's dialect by `register_app_factory`, and every surface of that dialect
    /// (its viewer included) resolves them through `manifest::examples_for_app`, which feeds the
    /// navbar dropdown. A plugin does not pass the list.
    pub fn editor<E: semio_plugin_decl_surface::ArtifactEditor>(self, def: semio_framework::AppDefinition) -> Self
    where
        PA: From<semio_plugin_instance_app::VcsArtifactApp<semio_plugin_decl_surface::EditorApp<E>, E::Members>>,
    {
        self.push_app(editor_registration::<E>(def), editor_instance::<E, PA>)
    }

    /// 🧳️ Registers one typed app from its plugin-independent [`AppRegistration`] and the marker `M` that builds its instances ([`AppCreate`]). Only this call names the plugin's app enum, so the crate that owns the app compiles the registration and the instance runtime once and the plugin crate stays free of both.
    pub fn registered<M: AppCreate>(self, registration: AppRegistration) -> Self
    where
        M::App: Into<PA>,
    {
        fn create<M: AppCreate, PA>(def: &semio_framework::AppDefinition, actor: protocol::ActorId, mounted_policy: semio_plugin_mounted_owner::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<PA, semio_framework::Fault>
        where
            M::App: Into<PA>,
        {
            M::create(def, actor, mounted_policy, identity).map(Into::into)
        }
        self.push_app(registration, create::<M, PA>)
    }

    /// 🚫️async: E4 fn-pointer slot — `create` is a bare, non-capturing fn pointer (see `document_app`'s `factory` doc).
    fn push_app(mut self, registration: AppRegistration, create: for<'a, 'b> fn(&semio_framework::AppDefinition, protocol::ActorId, semio_plugin_mounted_owner::MountedOwnerPolicyV1, &'a mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'b>) -> Result<PA, semio_framework::Fault>) -> Self {
        use semio_framework::kernel::{ArtifactKind, Rights, Scope};
        let AppRegistration { definition, examples, document_schema, codec, app_schema, writable } = registration;
        self.app_defs.push((App { definition: definition.clone(), examples }, semio_plugin_decl_registry::plugin_program::AppFactory { definition: definition.into(), registration: None, original_factory: None, create: Some(create), document_schema, codec }));
        self.app_schema_descriptors.push(app_schema);
        let builder = self.capability(CapabilityRequirement { artifact: ArtifactKind::Document, rights: Rights::Read, scope: Scope::App });
        if writable { builder.capability(CapabilityRequirement { artifact: ArtifactKind::Document, rights: Rights::Write, scope: Scope::App }) } else { builder }
    }

    /// 🗂️ Opt-in: registers `E`'s owner-mutation roster — see `viewer_mutation_roster`.
    ///
    /// 🚫️async: E4 fn-pointer slot — see `document_app`'s `owner_mutation_roster` doc.
    pub fn editor_mutation_roster<E: semio_plugin_decl_surface::ArtifactEditor>(mut self) -> Self
    where
        E::Mutation: protocol::SemanticMutation<E::Snapshot>,
    {
        fn owner_mutation_roster<E: semio_plugin_decl_surface::ArtifactEditor>() -> (&'static str, &'static [protocol::SemanticDescriptor], &'static [&'static str])
        where
            E::Mutation: protocol::SemanticMutation<E::Snapshot>,
        {
            (E::DOCUMENT_SCHEMA, <E::Mutation as protocol::SemanticMutation<E::Snapshot>>::kinds(), <E::Mutation as protocol::Mutation<E::Snapshot>>::INPUT_SCHEMAS)
        }
        self.owner_mutation_rosters.push(owner_mutation_roster::<E>);
        self
    }

    /// 🚀️ Declares one activation event — when the host should spin up an instance of this plugin
    /// (`📓️design-abi.md` §2/§3). Repeatable; idempotent for a byte-identical event.
pub fn activation(mut self, event: ActivationEvent) -> Self {
        self.descriptor.activation(event);
        self
    }

    /// 🧩️ Publishes one extension point other packages may attach to (`📓️design-abi.md` §5) —
    /// replaces the old Cargo `consumes` tag. Repeatable; idempotent for a byte-identical row.
pub fn extension_point(mut self, declaration: ExtensionPointDeclaration) -> Self {
        self.descriptor.extension_point(declaration);
        self
    }

    /// 🙏️ Declares one capability ask the broker resolves at install/link/runtime
    /// (`📓️design-abi.md` §5) — the NEW broker-scoped `kernel::CapabilityRequest`, not the older
    /// kernel-level `CapabilityRequirement` `.capability(..)` declares. Repeatable; idempotent for a
    /// byte-identical ask.
pub fn requests(mut self, request: CapabilityRequest) -> Self {
        self.descriptor.requests(request);
        self
    }

    /// 📏️ Merges one resource ceiling into this plugin's own (`📓️design-abi.md` §5) — only
    /// `schema`'s `Some` fields override; repeated calls layer without clobbering fields a previous
    /// call already set (see `merge_quota_schema`).
pub fn quota(mut self, schema: QuotaSchema) -> Self {
        self.descriptor.quota(schema);
        self
    }

    /// 🧩️ Opens the deployable component `id`: every app registered after this call and before the next one closes in that component,
    /// and the descriptor's `components` maps each to it, so a host loads only the component of the app it opens. A plugin that calls it
    /// once must register every app after a call; one that never calls it is a single component.
/// 📃️ Declares one app-owned exact window selection receipt channel.
pub fn window_selection_receipt(mut self,app_id:impl Into<String>,window_kind_id:impl Into<String>,action_id:impl Into<String>)->Self{
 self.descriptor.window_selection_receipt(semio_framework::MountedActionReceiptCapability{version:1,app_id:app_id.into(),window_kind_id:window_kind_id.into(),action_id:action_id.into()});self
}

/// 📎️ Declares one app-owned exact Picker custody receipt channel.
pub fn picker_custody_receipt(mut self,app_id:impl Into<String>,window_kind_id:impl Into<String>,action_id:impl Into<String>)->Self{
 self.descriptor.picker_custody_receipt(semio_framework::MountedActionReceiptCapability{version:1,app_id:app_id.into(),window_kind_id:window_kind_id.into(),action_id:action_id.into()});self
}

pub fn component(mut self, id: impl Into<String>) -> Self {
        let first_app = self.app_defs.len();
        self.descriptor.component(id.into(), first_app);
        self
    }

    /// 🚦️ Sets how this plugin's actor runs — default `Isolated` (`📓️design-abi.md` §5).
pub fn execution(mut self, mode: ExecutionMode) -> Self {
        self.descriptor.execution(mode);
        self
    }

    /// 📦️ Declares one asset bundled with this plugin, preloaded into `kernel::Event::InstanceOpen.
    /// assets` (`📓️design-abi.md` §2). Repeatable; idempotent for a byte-identical declaration.
pub fn asset(mut self, declaration: AssetDeclaration) -> Self {
        self.descriptor.asset(declaration);
        self
    }

    /// 🖼️ Declares the canvas assets a `wasm32-wasip2` guest needs to size and paint icons (the emoji face, the label face and the
    /// icon pack) as package assets and registers this guest's [`crate::reactor::package_asset`] as the canvas port's reader, so the
    /// port installs them once the host delivered them with the instance open. Plugins whose guests link Canvas call it once.
    #[cfg(feature = "canvas-runtime-assets")]
    pub fn canvas_runtime_assets(mut self) -> Self {
        semio_framework_canvas_assets::register_guest_asset_reader(semio_plugin_reactor_core::package_asset);
        for declaration in semio_framework_canvas_assets::guest_asset_declarations() {
            self = self.asset(AssetDeclaration {
                name: declaration.name,
                media_type: semio_framework::MediaType { class: semio_framework::MediaClass::Text, form: semio_framework::MediaForm::Document },
                size_bytes: declaration.size_bytes,
                sha256: declaration.sha256,
            });
        }
        self
    }

    /// 📚️ Assembles a library-only plugin through the typed boundary.
    pub fn try_library(self) -> Result<Plugin<PA>, PluginAssemblyError> {
        self.try_build()
    }

    /// ✅️ Builds plugin-local runtime authority before one all-registry commit.
    ///
    /// 🗂️ Resolve every declared contribution against this plugin's own (now-final) id — pure,
    /// no registry side effects — then gate-check the WHOLE candidate set (contract freeze §4)
    /// before anything commits.
    ///
    /// 💼️ MICROKERNEL-POOLED-ACTOR-PLUGIN-RUNTIME (terra-jobs-runtime) — "registered on bundle
    /// install like other builder registrations" per this packet's brief: folded here, in the
    /// SAME `try_build()` call that installs every other builder registration, rather than
    /// deferred to a separate hook.
    pub fn try_build(self) -> Result<Plugin<PA>, PluginAssemblyError> {
        let Self {
            plugin_id,
            tags,
            package_id,
            label,
            version,
            artifacts,
            hosted_artifacts,
            schema_documents,
            artifact_definitions,
            mut capabilities,
            commands,
            jobs,
            routed_inferences,
            artifact_kinds,
            host_media_handlers,
            flow_extensions,
            foreign_document_codecs,
            dependencies,
            contributions,
            topic_contributions,
            action_sets,
            owner_mutation_rosters,
            mut app_defs,
            mut app_schema_descriptors,
            document_app_ids,
            declared_artifacts,
            descriptor,
            _state: _,
        } = self;
        let label = label.ok_or_else(|| PluginAssemblyError::new("plugin-assembly.label", "typestate-ready builder has no label"))?;
        let version = version.ok_or_else(|| PluginAssemblyError::new("plugin-assembly.version", "typestate-ready builder has no version"))?;
        let package_id = package_id.ok_or_else(|| PluginAssemblyError::new("plugin-assembly.package-id", "component package identity was not declared"))?;
        let package_suffix = package_id.strip_prefix("semio:").ok_or_else(|| PluginAssemblyError::new("plugin-assembly.package-id", "component package identity must use the semio namespace"))?;
        if package_suffix != plugin_id
            || package_suffix.is_empty()
            || package_suffix.starts_with('-')
            || package_suffix.ends_with('-')
            || package_suffix.contains("--")
            || !package_suffix.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        {
            return Err(PluginAssemblyError::new("plugin-assembly.package-id", "component package identity must exactly match semio:<plugin-id> in canonical lowercase form"));
        }
        semio_framework::PluginManifest::check_tags(&tags).map_err(|error| PluginAssemblyError::new("plugin-assembly.tags", error.to_string()))?;
        semio_plugin_extension::preflight_artifact_declarations(&plugin_id, &declared_artifacts)?;
        let component_app_ids: Vec<String> = app_defs.iter().map(|(app, _)| app.definition.id.clone()).collect();
        let declared_registration = semio_plugin_decl_registry::declarations::project_artifact_declarations(&declared_artifacts).map_err(PluginAssemblyError::from_fault)?;
        if descriptor.declares_components() && !declared_registration.app_defs.is_empty() {
            return Err(PluginAssemblyError::new("plugin-assembly.components", "an app projected from an artifact declaration closes in no declared component"));
        }
        app_defs.extend(declared_registration.app_defs);
        app_schema_descriptors.extend(declared_registration.app_schema_descriptors);
        capabilities.extend(declared_registration.capabilities);
        let mut definitions = ArtifactDefinitionRegistry::new();
        for definition in artifact_definitions {
            semio_plugin_identity::preflight_artifact_identity(&plugin_id, definition.identity().as_str())?;
            definitions.register(definition).map_err(PluginAssemblyError::definition)?;
        }
        for declaration in &artifacts {
            declaration.preflight(&plugin_id, &mut definitions)?;
        }
        let mut hosted_kinds = BTreeSet::new();
        for declaration in &hosted_artifacts {
            declaration.preflight_hosted(&plugin_id, &dependencies)?;
            if !hosted_kinds.insert(declaration.definition().identity().as_str()) {
                return Err(PluginAssemblyError::new("plugin-assembly.hosted-artifact-repeated", format!("plugin {plugin_id:?} hosts {:?} twice", declaration.definition().identity().as_str())));
            }
        }
        let mut declared_media_kinds = BTreeMap::new();
        for spec in artifact_kinds.iter().chain(app_defs.iter().flat_map(|(app, _)| app.definition.artifact_kinds.iter())) {
            if spec.id.trim().is_empty() || spec.schema.trim().is_empty() {
                return Err(PluginAssemblyError::new("plugin-assembly.media-kind", "artifact-kind contributions require non-empty id and schema"));
            }
            if let Some(existing) = declared_media_kinds.get(&spec.id) {
                if existing != spec {
                    return Err(PluginAssemblyError::new("plugin-assembly.media-kind", format!("artifact kind {:?} has conflicting descriptors", spec.id)));
                }
            } else {
                declared_media_kinds.insert(spec.id.clone(), spec.clone());
            }
        }
        for declaration in &host_media_handlers {
            declaration.preflight(&plugin_id, &declared_media_kinds)?;
        }
        for declaration in &flow_extensions {
            declaration.preflight(&plugin_id)?;
        }
        for (owner, documents) in &schema_documents {
            if owner.is_empty() || documents.scope.is_empty() || documents.scope.trim() != documents.scope || !(owner == &plugin_id || dependencies.iter().any(|dependency| &dependency.plugin_id == owner)) {
                return Err(PluginAssemblyError::new(
                    "plugin-assembly.schema-documents-owner",
                    format!("plugin {plugin_id:?} declares shared schema documents of {:?} without its own or a direct dependency's owner authority {owner:?}", documents.scope),
                ));
            }
        }
        let document_app_ids: BTreeSet<_> = document_app_ids.into_iter().collect();
        for codec in &foreign_document_codecs {
            codec.preflight_foreign(&document_app_ids)?;
        }
        let mut app_schemas = Vec::new();
        for get_schema in app_schema_descriptors {
            if let Some(descriptor) = get_schema() {
                app_schemas.push(descriptor);
            }
        }
        let plan = semio_plugin_decl_registry::artifact_registration::ArtifactRegistrationPlan::from_declarations(&artifacts, &hosted_artifacts, app_schemas, &foreign_document_codecs, &plugin_id, host_media_handlers, flow_extensions, routed_inferences);
        let (mut runtime, registry_plan) = plan.into_runtime(definitions)?;

        let mut contribution_descriptors = Vec::with_capacity(contributions.len());
        let mut contributed_inference_services = Vec::new();
        let mut contributed_mutation_runtime = Vec::new();
        for contribution in contributions {
            let (descriptor, inference_services, mutation_runtime) = contribution.resolve(&plugin_id);
            contribution_descriptors.push(descriptor);
            contributed_inference_services.extend(inference_services);
            contributed_mutation_runtime.extend(mutation_runtime);
        }
        semio_plugin_decl_registry::artifact_registration::register_contributions(&plugin_id, &dependencies, &contribution_descriptors).map_err(|error| PluginAssemblyError::new("plugin-assembly.contribution-gate", error.to_string()))?;
        semio_plugin_extension::commit_artifact_declarations(&plugin_id, &declared_artifacts)?;
        let executable_inference_services: Vec<_> = artifacts.iter().flat_map(|declaration| declaration.inference_services.iter().copied()).chain(contributed_inference_services.iter().copied()).collect();
        semio_plugin_extension::artifact_inference::register_artifact_inference_services(executable_inference_services).map_err(|error| PluginAssemblyError::new("plugin-assembly.declaration-inference-service", error.to_string()))?;
        runtime.retain_document_bindings(semio_plugin_decl_registry::declarations::artifact_declaration_bindings(&plugin_id, &declared_artifacts));
        runtime.share_schema_documents(schema_documents.into_iter().map(|(_, documents)| documents).collect());
        runtime.publish_declared_catalogs()?;
        runtime.extend_contributions(contributed_inference_services, &owner_mutation_rosters, contributed_mutation_runtime)?;

        let mut plugin = Plugin::new(plugin_id.clone(), label, version).with_runtime_registry(runtime);
        plugin.manifest.tags = tags;
        plugin.manifest.dependencies = dependencies;
        plugin.manifest.contributions = contribution_descriptors;
        plugin.manifest.topic_contributions = topic_contributions;
        for declaration in &hosted_artifacts {
            let rows = declaration.hosted_kinds()?;
            plugin.manifest.hosted_artifact_kinds.extend(rows.into_iter().filter(|row| {
                !artifact_kinds.iter().any(|kind| kind.id == row.id && kind.schema == row.schema)
            }));
        }
        for capability in artifacts.into_iter().chain(hosted_artifacts).flat_map(|declaration| declaration.capabilities).chain(capabilities) {
            plugin = plugin.capability(capability);
        }
        for (command, handler) in commands {
            plugin = plugin.plugin_command(command, handler);
        }
        for (kind, factory) in jobs {
            if !semio_plugin_reactor_jobs::register_bounded_job_kind(kind, factory){return Err(PluginAssemblyError::new("plugin-assembly.job-capacity","original job kind registry has no free declaration slot"))}
        }
        for kind in artifact_kinds {
            plugin = plugin.artifact_kind(kind);
        }
        for (app, factory) in app_defs {
            plugin = plugin.register_app_factory(app, factory);
        }
        for (id, member) in action_sets {
            plugin.manifest.share_actions(id, member).map_err(|fault| PluginAssemblyError::new("plugin-assembly.action-set", fault))?;
        }
        if let Some(breach) = semio_plugin_decl_registry::artifact_registration::surface_dependency_breaches(&plugin.manifest).into_iter().next() {
            return Err(PluginAssemblyError::new("plugin-assembly.surface-dependency-gate", breach));
        }
        semio_plugin_decl_registry::artifact_registration::host_foreign_surface_kinds(&mut plugin.manifest);
        let PluginDescriptorParts{activation_events,capability_requests,extension_points,execution,quotas,assets,components,window_selection_receipts,picker_custody_receipts}=descriptor.into_parts(&component_app_ids).map_err(|error| PluginAssemblyError::new("plugin-assembly.components", error))?;
        for capability in window_selection_receipts.iter().chain(&picker_custody_receipts) {
            let app=plugin.manifest.apps.iter().find(|app|app.id==capability.app_id).ok_or_else(||PluginAssemblyError::new("plugin-assembly.receipt-capability","receipt app is absent"))?;
            let resolved=plugin.manifest.resolved_app(app);
            let window=resolved.window_kinds.iter().find(|window|window.id==capability.window_kind_id).ok_or_else(||PluginAssemblyError::new("plugin-assembly.receipt-capability","receipt window is absent"))?;
            if !semio_framework::resolve_window_actions(&resolved,window).iter().any(|action|action.id==capability.action_id){return Err(PluginAssemblyError::new("plugin-assembly.receipt-capability","receipt action is not offered by the window"));}
        }
        let assembly = semio_framework_schema_registry::assembly::begin().map_err(|error| PluginAssemblyError::new("plugin-assembly.unavailable", error.to_string()))?;
        semio_plugin_decl_registry::artifact_registration::commit_artifact_registration_plan(&assembly, registry_plan)?;
        plugin.commit_original_producers();
        Ok(plugin.with_descriptor_extras(semio_plugin_plugin_program::PluginDescriptorExtras { package_id, activation_events, capability_requests, extension_points, execution, quotas, assets, components, window_selection_receipts, picker_custody_receipts }))
    }
}

//#region 🧪️DependencyContributionFixtureMount

//#endregion 🧪️DependencyContributionFixtureMount




#[path="🌱️surfaces/🦀️.rs"]
mod original_surfaces;
