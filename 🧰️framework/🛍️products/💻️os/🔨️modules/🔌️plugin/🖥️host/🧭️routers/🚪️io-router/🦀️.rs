//! 🚪️ Io router: the io router with its route keys, ranking, route walk, conflict and re-entry checks and the router implementation. See [`super`].

use super::*;

//#region 🔖️IoRouter
/// 🌉️ Ticket 26/08/10/ARTIFACT-SYSTEM-OVERHAUL-REAL-CODECS-RUNTIME-REUSE-EVOLUTION (D3): the host
/// half of cross-plugin artifact reuse. Each `WasmPluginRuntime`'s own in-guest `IO_REGISTRY` only
/// ever sees composers registered inside ITS OWN wasm linear memory; this router is what makes a
/// key owned by plugin B actually reachable from plugin A's `host.io-compose` import — a single
/// shared table (keyed exactly like `semio_os_kernel::io::IoKey`) built by calling `list-artifact-
/// dialects` on every plugin as it loads, mapping each key to the plugin id that owns it, plus a
/// handle to that plugin's own `WasmPluginRuntime` to actually forward the call.
pub struct IoRouter {
    pub(super) state: Mutex<IoRouterState>,
}

struct IoRouterState {
    pub(super) routes: HashMap<semio_os_kernel::io::IoKey, String>,
    pub(super) runtimes: HashMap<String, PluginRegistration>,
    /// 🌉️ CLEAN-ARTIFACT-STANDARD-SUBSET-MECHANISM (W1-D): the NEW mechanism's merged cross-plugin
    /// graph — `(from, into) -> IoEntryRoute` — built from every plugin's `list-io-entries` roster,
    /// separate from `routes` above (OLD `IoKey`-keyed graph). `BTreeMap` (not `HashMap`) is load-
    /// bearing: `resolve_io_route`'s determinism proof depends on canonical iteration order, mirroring
    /// `io::io_mechanism`'s own `EntryMap`.
    io_entries: BTreeMap<IoEntryKey, IoEntryRoute>,
}

/// 🌉️ One edge of the NEW mechanism's merged graph: `(from, into)`.
pub type IoEntryKey = (semio_framework_artifact_reference::ArtifactDialect, semio_framework_artifact_reference::ArtifactDialect);

/// 🌉️ One edge's owner + declared strength — erased from the owning plugin's `IoEntryDescriptor`,
/// plus which plugin registered it (needed by `run_io`'s reentrancy guard and `identify`'s fan-out).
#[derive(Clone, Debug, PartialEq)]
pub struct IoEntryRoute {
    pub owner: String,
    pub fidelity: semio_framework::io_schema::IoFidelity,
    pub sniffs: bool,
}

/// 🌉️ Inverse of `io_schema::Confidence::rank()` — the WIT `io-sniff` guest export returns a raw
/// `u8` rank byte, so the host reconstructs the typed `Confidence` from it before merging.
fn rank_to_io_confidence(rank: u8) -> semio_framework::io_schema::Confidence {
    match rank {
        3 => semio_framework::io_schema::Confidence::High,
        2 => semio_framework::io_schema::Confidence::Medium,
        1 => semio_framework::io_schema::Confidence::Low,
        _ => semio_framework::io_schema::Confidence::None,
    }
}

/// 🌉️ [`best_io_route`](semio_framework::io_schema::best_io_route) over the merged multi-plugin graph: a function of the
/// `(from, into)` key set only, never of plugin load order. Pure — no lock, no wasm call.
pub fn resolve_io_route(graph: &BTreeMap<IoEntryKey, IoEntryRoute>, from: &semio_framework_artifact_reference::ArtifactDialect, into: &semio_framework_artifact_reference::ArtifactDialect, max_hops: u8) -> Result<semio_framework::io_schema::IoRoute, PluginHostError> {
    use semio_framework_artifact_reference::io::text::artifact_reference::DialectCoordinateText as _;

    let entries = graph.iter().map(|((from, into), route)| semio_framework::io_schema::IoEntryDescriptor { from: from.clone(), into: into.clone(), fidelity: route.fidelity, sniffs: route.sniffs });
    semio_framework::io_schema::best_io_route(entries, from, into, max_hops)
        .ok_or_else(|| PluginHostError::Plugin(format!("no io route from {} to {} within {} hops", from.to_coordinate(), into.to_coordinate(), max_hops.min(semio_framework::io_schema::IO_ROUTE_MAX_HOPS))))
}

/// 🌉️ Pure preflight check behind `IoRouter::register_plugin`'s io-entries half: does merging
/// `plugin_id`'s `incoming` roster (its `list-io-entries` wire bytes, decoded) into `existing`
/// claim a `(from, into)` key a DIFFERENT plugin already owns? `None` means the merge is safe
/// (either a brand-new key, or `plugin_id` re-claiming its OWN key — idempotent). Extracted as its
/// own function so the conflict rule is unit-testable without a real `Arc<WasmPluginRuntime>`.
pub fn io_entries_conflict(existing: &BTreeMap<IoEntryKey, IoEntryRoute>, plugin_id: &str, incoming: &[semio_framework::io_schema::IoEntryDescriptor]) -> Option<PluginHostError> {
    for descriptor in incoming {
        let key: IoEntryKey = (descriptor.from.clone(), descriptor.into.clone());
        if let Some(current) = existing.get(&key) {
            if current.owner != plugin_id {
                return Some(PluginHostError::IoEntryRouteConflict(Box::new(IoEntryRouteConflict { from: key.0, into: key.1, existing_plugin: current.owner.clone(), incoming_plugin: plugin_id.to_string() })));
            }
        }
    }
    None
}

/// 🌉️ Pure predicate behind `IoRouter::run_io`'s reentrancy guard: does ANY hop of `route`, per
/// `graph`, belong to `calling_plugin_id`? Returns the FIRST such hop's `(from, into)` for the
/// error message, or `None` if the whole route is safe to execute. Extracted as its own function so
/// the guard is unit-testable without a real `Arc<WasmPluginRuntime>` (`run_io` needs one for every
/// OTHER hop it actually executes; this predicate needs none).
pub fn route_reenters_calling_plugin<'route>(
    graph: &BTreeMap<IoEntryKey, IoEntryRoute>,
    route: &'route semio_framework::io_schema::IoRoute,
    calling_plugin_id: &str,
) -> Option<(&'route semio_framework_artifact_reference::ArtifactDialect, &'route semio_framework_artifact_reference::ArtifactDialect)> {
    route.hops.iter().find_map(|hop| {
        let owner = &graph.get(&(hop.from.clone(), hop.into.clone()))?.owner;
        (owner == calling_plugin_id).then_some((&hop.from, &hop.into))
    })
}

/// 🌉️ The `semio.io-run` / `semio.io-sniff` job input: source and target coordinates over the decoded payload.
fn io_job_input(source: &str, target: &str, payload: &[u8]) -> Result<Vec<u8>, PluginHostError> {
    #[derive(ToValue)]
    struct IoJobInputWire<'a> {
        source: &'a str,
        target: &'a str,
        payload: semio_framework::io_schema::IoPayload,
    }
    let payload_text = std::str::from_utf8(payload).map_err(|error| PluginHostError::Json(error.to_string()))?;
    let payload: semio_framework::io_schema::IoPayload = semio_framework_pack_json::from_json_str(payload_text, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| PluginHostError::Json(error.to_string()))?;
    Ok(semio_framework_pack_json::to_json_string(&IoJobInputWire { source, target, payload }).into_bytes())
}

impl IoRouter {
    pub fn new() -> Self {
        Self { state: Mutex::new(IoRouterState { routes: HashMap::new(), runtimes: HashMap::new(), io_entries: BTreeMap::new() }) }
    }

    /// 📌️ Registers one already-instantiated plugin's `PluginInstanceHandle` + merges its composer
    /// roster into the shared route table, AND (CLEAN-ARTIFACT-STANDARD-SUBSET-MECHANISM W1-D) its
    /// NEW `list-io-entries` roster into `state.io_entries`. Call once per plugin, after its
    /// `describe()` `PackageDescriptor` (packet E1) has been decoded — `world actor` has no runtime
    /// `list-artifact-dialects`/`list-io-entries` guest export anymore (`📜️.wit`'s own
    /// `describe` interface doc: "everything a plugin ... used to expose as separate `list-*` WIT
    /// exports ... is now static data inside this one descriptor instead"), so both rosters are the
    /// CALLER's job to decode and pass in — this function makes no wasm call at all. Both graphs
    /// preflight BEFORE either commits — a conflict in either leaves BOTH untouched, matching this
    /// file's existing all-or-nothing registration shape.
    pub async fn register_plugin(
        &self,
        plugin_id: &str,
        registration: PluginRegistration,
        artifact_dialect_entries: &[(semio_framework_artifact_reference::ArtifactDialect, Vec<semio_framework_artifact_reference::ArtifactDialect>)],
        io_entries: &[semio_framework::io_schema::IoEntryDescriptor],
    ) -> Result<(), PluginHostError> {
        let mut candidate_routes = Vec::new();
        for (writes, reads) in artifact_dialect_entries {
            for read in reads {
                candidate_routes.push(semio_os_kernel::io::IoKey {
                    artifact_kind: writes.artifact_kind.clone(),
                    standard: writes.standard.clone(),
                    subset: writes.subset.clone(),
                    direction: semio_os_kernel::io::IoDirection::Import,
                    format_kind: read.artifact_kind.clone(),
                    format_standard: read.standard.clone(),
                    format_subset: read.subset.clone(),
                });
                candidate_routes.push(semio_os_kernel::io::IoKey {
                    artifact_kind: read.artifact_kind.clone(),
                    standard: read.standard.clone(),
                    subset: read.subset.clone(),
                    direction: semio_os_kernel::io::IoDirection::Export,
                    format_kind: writes.artifact_kind.clone(),
                    format_standard: writes.standard.clone(),
                    format_subset: writes.subset.clone(),
                });
            }
        }
        let mut state = self.state.lock().map_err(|_| PluginHostError::LockPoisoned("io router"))?;
        if let Some(existing) = state.runtimes.get(plugin_id) {
            if *existing != registration {
                return Err(PluginHostError::PluginRuntimeConflict { plugin_id: plugin_id.to_owned() });
            }
        }
        for key in &candidate_routes {
            if let Some(existing_plugin) = state.routes.get(key) {
                if existing_plugin != plugin_id {
                    return Err(PluginHostError::IoRouteConflict(Box::new(IoRouteConflict { key: key.clone(), existing_plugin: existing_plugin.clone(), incoming_plugin: plugin_id.to_owned() })));
                }
            }
        }
        if let Some(conflict) = io_entries_conflict(&state.io_entries, plugin_id, io_entries) {
            return Err(conflict);
        }
        state.runtimes.entry(plugin_id.to_owned()).or_insert(registration);
        for key in candidate_routes {
            state.routes.entry(key).or_insert_with(|| plugin_id.to_owned());
        }
        for descriptor in io_entries {
            let key: IoEntryKey = (descriptor.from.clone(), descriptor.into.clone());
            state.io_entries.entry(key).or_insert(IoEntryRoute { owner: plugin_id.to_owned(), fidelity: descriptor.fidelity, sniffs: descriptor.sniffs });
        }
        Ok(())
    }

    /// 📊️ `N plugins / M keys` — logged at boot so a dev-boot smoke test can confirm the router
    /// actually picked up more than zero cross-plugin routes.
    pub async fn stats(&self) -> Result<(usize, usize), PluginHostError> {
        let state = self.state.lock().map_err(|_| PluginHostError::LockPoisoned("io router"))?;
        Ok((state.runtimes.len(), state.routes.len()))
    }

    /// 🌉️ Resolves `key` (JSON wire bytes) to whichever OTHER plugin owns it. Refuses to route back
    /// into `calling_plugin_id` itself: the target plugin's `artifact-compose` guest handler is
    /// local-only by construction (see `io::wire_artifact_compose`'s own doc comment) and never calls
    /// `io-compose` again, so every route is exactly one hop — the self-route guard is what keeps a
    /// plugin from ever needing to reason about calling back into its own in-flight `Store` mutex
    /// (which would deadlock, since that mutex is already held by the caller of this very host call).
    /// 🧬️ MICROKERNEL-POOLED-ACTOR-PLUGIN-RUNTIME (cold-kinds): resolution (unchanged) now feeds a
    /// REAL dispatch — `PluginInstanceHandle::compose` driving the owner's own `semio.compose` cold
    /// job through `run_job_on_worker`, the same post-turn relay `run_io`/`identify`
    /// below already use. The guest body is the live `compose-await` packet's, not this file's —
    /// until it registers `"semio.compose"`, this surfaces the OWNER's own `job.unknown-kind` fault
    /// (a real, dynamic failure reflecting actual guest state) rather than the previous hand-written
    /// permanent host refusal. Once `compose-await` lands, this exact code starts succeeding with no
    /// further host change.
    pub async fn compose(&self, calling_plugin_id: &str, key_bytes: &[u8], sources_bytes: &[u8], drivers: PluginCallDrivers<'_>) -> Result<Vec<u8>, PluginHostError> {
        let key_text = std::str::from_utf8(key_bytes).map_err(|error| PluginHostError::Json(error.to_string()))?;
        let key: semio_os_kernel::io::IoKey = semio_framework_pack_json::from_json_str(key_text, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| PluginHostError::Json(error.to_string()))?;
        let registration = {
            let state = self.state.lock().map_err(|_| PluginHostError::LockPoisoned("io router"))?;
            let owner = state
                .routes
                .get(&key)
                .cloned()
                .ok_or_else(|| PluginHostError::Plugin(format!("no plugin registered for {}/{}/{} {:?} {}/{}/{}", key.artifact_kind, key.standard, key.subset, key.direction, key.format_kind, key.format_standard, key.format_subset)))?;
            if owner == calling_plugin_id {
                return Err(PluginHostError::Plugin(format!("io-compose refused: plugin `{calling_plugin_id}` would be routing to itself (should have resolved locally)")));
            }
            state.runtimes.get(&owner).cloned().ok_or_else(|| PluginHostError::Plugin(format!("plugin `{owner}` owns this key but its instance handle is not registered with the router")))?
        };
        #[derive(serde::Serialize, ToValue)]
        struct ComposeInput {
            key: Vec<u8>,
            sources: Vec<u8>,
        }
        let input = semio_framework_pack_json::to_json_string(&ComposeInput { key: key_bytes.to_vec(), sources: sources_bytes.to_vec() }).into_bytes();
        call_plugin(&registration, JOB_KIND_COMPOSE, &input, drivers().map_err(|error|PluginHostError::native_io(error))?).await
    }

    /// 📚️ Every dialect ANY loaded plugin can move `artifact_kind` through in `direction`
    /// ("import"|"export"), JSON `Vec<ArtifactDialect>` bytes.
    pub async fn dialects(&self, artifact_kind: &str, direction: &str) -> Result<Vec<u8>, PluginHostError> {
        let direction = match direction {
            "import" => semio_os_kernel::io::IoDirection::Import,
            "export" => semio_os_kernel::io::IoDirection::Export,
            other => return Err(PluginHostError::Plugin(format!("unknown io direction `{other}` (expected \"import\" or \"export\")"))),
        };
        let state = self.state.lock().map_err(|_| PluginHostError::LockPoisoned("io router"))?;
        let dialects: Vec<semio_framework_artifact_reference::ArtifactDialect> = state
            .routes
            .keys()
            .filter(|key| key.artifact_kind == artifact_kind && key.direction == direction)
            .map(|key| semio_framework_artifact_reference::ArtifactDialect { artifact_kind: key.format_kind.clone(), standard: key.format_standard.clone(), subset: key.format_subset.clone() })
            .collect();
        Ok(semio_framework_pack_json::to_json_string(&dialects).into_bytes())
    }

    /// 🌉️ CLEAN-ARTIFACT-STANDARD-SUBSET-MECHANISM (W1-D): resolves the deterministic best route `from -> into` over the merged `io_entries` graph — the WIT `io-routes`
    /// host import. JSON `io_schema::IoRoute` bytes.
    pub async fn io_routes(&self, from: &str, into: &str) -> Result<Vec<u8>, PluginHostError> {
use semio_framework_artifact_reference::io::text::artifact_reference::{DialectCoordinateText as _};

        let from = semio_framework_artifact_reference::ArtifactDialect::parse_coordinate(from).map_err(|error| PluginHostError::Plugin(error.to_string()))?;
        let into = semio_framework_artifact_reference::ArtifactDialect::parse_coordinate(into).map_err(|error| PluginHostError::Plugin(error.to_string()))?;
        let state = self.state.lock().map_err(|_| PluginHostError::LockPoisoned("io router"))?;
        let route = resolve_io_route(&state.io_entries, &from, &into, semio_framework::io_schema::IO_ROUTE_MAX_HOPS)?;
        drop(state);
        Ok(semio_framework_pack_json::to_json_string(&route).into_bytes())
    }

    /// 🌉️ Executes the whole resolved `from -> into` route, hop by hop on each owner's post-turn job instance. The route and every
    /// owner resolve before anything runs, holding the router's lock only for that lookup.
    ///
    /// `in_flight` names the plugin whose guest call is still waiting for this answer: a route with a hop of its own would call into
    /// that non-reentrant store and deadlock, so the whole route is refused without partial execution. Effects of a turn that has
    /// returned pass `None`, which runs every hop.
    pub async fn run_io(&self, in_flight: Option<&str>, from: &str, into: &str, payload: Vec<u8>, drivers: PluginCallDrivers<'_>) -> Result<Vec<u8>, PluginHostError> {
        self.run_io_with(in_flight, from, into, payload, |registration, kind, input| async move { call_plugin(&registration, kind, &input, drivers().map_err(PluginHostError::native_io)?).await }).await
    }

    /// 🔌️ [`IoRouter::run_io`] over any `call` that runs one cold job on a registered plugin.
    pub async fn run_io_with<F: std::future::Future<Output = Result<Vec<u8>, PluginHostError>>>(&self, in_flight: Option<&str>, from: &str, into: &str, payload: Vec<u8>, mut call: impl FnMut(PluginRegistration, &'static str, Vec<u8>) -> F) -> Result<Vec<u8>, PluginHostError> {
use semio_framework_artifact_reference::io::text::artifact_reference::{DialectCoordinateText as _};

        let from_dialect = semio_framework_artifact_reference::ArtifactDialect::parse_coordinate(from).map_err(|error| PluginHostError::Plugin(error.to_string()))?;
        let into_dialect = semio_framework_artifact_reference::ArtifactDialect::parse_coordinate(into).map_err(|error| PluginHostError::Plugin(error.to_string()))?;
        let hops = {
            let state = self.state.lock().map_err(|_| PluginHostError::LockPoisoned("io router"))?;
            let route = resolve_io_route(&state.io_entries, &from_dialect, &into_dialect, semio_framework::io_schema::IO_ROUTE_MAX_HOPS)?;
            if let Some((calling_plugin_id, reentrant_hop)) = in_flight.and_then(|plugin| Some((plugin, route_reenters_calling_plugin(&state.io_entries, &route, plugin)?))) {
                return Err(PluginHostError::Plugin(format!(
                    "io-run refused: hop {} -> {} is owned by the calling plugin `{calling_plugin_id}` itself — executing it would re-enter that plugin's own in-flight, non-reentrant store lock",
                    reentrant_hop.0.to_coordinate(),
                    reentrant_hop.1.to_coordinate()
                )));
            }
            let mut hops = Vec::with_capacity(route.hops.len());
            for hop in &route.hops {
                let key: IoEntryKey = (hop.from.clone(), hop.into.clone());
                let from_coord = hop.from.to_coordinate();
                let into_coord = hop.into.to_coordinate();
                let owner = state.io_entries.get(&key).map(|entry| entry.owner.clone()).ok_or_else(|| PluginHostError::Plugin(format!("io-run: hop {from_coord} -> {into_coord} vanished from the router between resolve and execute")))?;
                let runtime = state.runtimes.get(&owner).cloned().ok_or_else(|| PluginHostError::Plugin(format!("plugin `{owner}` owns hop {from_coord} -> {into_coord} but its runtime is not registered with the router")))?;
                hops.push((from_coord, into_coord, runtime));
            }
            hops
        };
        let mut current = payload;
        for (from_coordinate, into_coordinate, runtime) in hops {
            let input = io_job_input(&from_coordinate, &into_coordinate, &current)?;
            current = call(runtime, JOB_KIND_IO_RUN, input).await?;
        }
        Ok(current)
    }

    /// 🔍️ Fans `io-sniff` out across every loaded plugin's carrier entries except those of `in_flight` — the `io-identify`
    /// query. Raw bytes that are UTF-8 are also sniffed by the text carrier's entries (`IoPayload::carriers`). JSON
    /// `Vec<(ArtifactDialect, Confidence)>` bytes, one row per dialect at its highest confidence, sorted by confidence descending
    /// then coordinate ascending — the order `io::io_mechanism::io_identify` produces for the guest-local case.
    pub async fn identify(&self, in_flight: Option<&str>, payload_bytes: Vec<u8>, drivers: PluginCallDrivers<'_>) -> Result<Vec<u8>, PluginHostError> {
        self.identify_with(in_flight, payload_bytes, |registration, kind, input| async move { call_plugin(&registration, kind, &input, drivers().map_err(PluginHostError::native_io)?).await }).await
    }

    /// 🔌️ [`IoRouter::identify`] over any `call` that runs one cold job on a registered plugin.
    pub async fn identify_with<F: std::future::Future<Output = Result<Vec<u8>, PluginHostError>>>(&self, in_flight: Option<&str>, payload_bytes: Vec<u8>, mut call: impl FnMut(PluginRegistration, &'static str, Vec<u8>) -> F) -> Result<Vec<u8>, PluginHostError> {
        use semio_framework_artifact_reference::io::text::artifact_reference::{DialectCoordinateText as _};

        let payload_text = std::str::from_utf8(&payload_bytes).map_err(|error| PluginHostError::Json(error.to_string()))?;
        let payload: semio_framework::io_schema::IoPayload = semio_framework_pack_json::from_json_str(payload_text, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| PluginHostError::Json(error.to_string()))?;
        let mut found: BTreeMap<String, (semio_framework_artifact_reference::ArtifactDialect, semio_framework::io_schema::Confidence)> = BTreeMap::new();
        for (carrier, payload) in payload.carriers() {
            let carrier = semio_framework_artifact_reference::ArtifactDialect::from(carrier);
            let candidates: Vec<(semio_framework_artifact_reference::ArtifactDialect, PluginRegistration)> = {
                let state = self.state.lock().map_err(|_| PluginHostError::LockPoisoned("io router"))?;
                let mut candidates = Vec::new();
                for ((_, into), route) in state.io_entries.iter().filter(|((from, _), route)| *from == carrier && route.sniffs && Some(route.owner.as_str()) != in_flight) {
                    let runtime = state.runtimes.get(&route.owner).cloned().ok_or_else(|| PluginHostError::Plugin(format!("plugin `{}` owns a carrier io entry but its runtime is not registered with the router", route.owner)))?;
                    candidates.push((into.clone(), runtime));
                }
                candidates
            };
            let payload_json = semio_framework_pack_json::to_json_string(&payload);
            for (into, runtime) in candidates {
                let input = io_job_input(&carrier.to_coordinate(), &into.to_coordinate(), payload_json.as_bytes())?;
                let sniffed = call(runtime, JOB_KIND_IO_SNIFF, input).await?;
                let rank = sniffed.first().copied().ok_or_else(|| PluginHostError::Plugin("semio.io-sniff job returned an empty result".to_string()))?;
                let confidence = rank_to_io_confidence(rank);
                if confidence == semio_framework::io_schema::Confidence::None {
                    continue;
                }
                let best = found.entry(into.to_coordinate()).or_insert((into, confidence));
                if confidence.rank() > best.1.rank() {
                    best.1 = confidence;
                }
            }
        }
        let mut found: Vec<(semio_framework_artifact_reference::ArtifactDialect, semio_framework::io_schema::Confidence)> = found.into_values().collect();
        found.sort_by_key(|(_, confidence)| std::cmp::Reverse(confidence.rank()));
        Ok(semio_framework_pack_json::to_json_string(&found).into_bytes())
    }

    /// ✂️ PLUGIN-DEPENDENCIES-ARTIFACT-CONTRIBUTIONS-AND-COMPOSITE-MUTATIONS (W2-A): drops
    /// `plugin_id`'s runtime handle and every route it owns — required before a hot-reloaded
    /// plugin can re-register a FRESH `Arc<WasmPluginRuntime>` under the same id (`register_plugin`'s
    /// `PluginRuntimeConflict` check would otherwise reject the new `Arc` as a different pointer for
    /// an already-registered plugin id) and before an unload actually drops the runtime. Also drops
    /// every NEW-mechanism `io_entries` row `plugin_id` owns (W1-D).
    pub async fn unregister_plugin(&self, plugin_id: &str) -> Result<(), PluginHostError> {
        let mut state = self.state.lock().map_err(|_| PluginHostError::LockPoisoned("io router"))?;
        state.runtimes.remove(plugin_id);
        state.routes.retain(|_, owner| owner != plugin_id);
        state.io_entries.retain(|_, route| route.owner != plugin_id);
        Ok(())
    }
}

impl Default for IoRouter {
    fn default() -> Self {
        Self::new()
    }
}
//#endregion 🔖️IoRouter

#[path = "⚡️effects/🦀️.rs"]
mod effects;
