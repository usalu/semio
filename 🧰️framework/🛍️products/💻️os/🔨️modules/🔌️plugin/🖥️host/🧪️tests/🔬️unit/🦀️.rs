
use std::sync::Arc;
use std::collections::BTreeMap;
use semio_framework::kernel::Budget;
use semio_plugin_host_guest_runtime::{GuestRuntimes, PackageRef, WasmtimeRuntime};
use semio_plugin_host_routers::{PluginRegistration, IoEntryKey, IoEntryRoute, IoRouter, io_entries_conflict, resolve_io_route, route_reenters_calling_plugin};
use semio_plugin_guest_contract::{PluginHostError, TurnFault};
use semio_framework_actor::{PackageHash, PackageId, ActorId as RuntimeActorId};
use semio_plugin_host_engine::SharedEngineConfig;
#[cfg(any(test, feature = "testkit"))]
use semio_plugin_host_guest_runtime::MockGuestRuntime;
#[cfg(any(test, feature = "testkit"))]
use semio_plugin_host_engine::minimal_component_without_actor_world;
use semio_plugin_host_guest_runtime::GuestRuntime as _;

//#region 🔖️IoRouterW1d
/// 🌉️ CLEAN-ARTIFACT-STANDARD-SUBSET-MECHANISM (W1-D): the NEW `IoRouter` mechanism's own
/// route-resolution/determinism/reentrancy tests. Pure — `resolve_io_route`/
/// `route_reenters_calling_plugin` take a synthetic `BTreeMap<IoEntryKey, IoEntryRoute>`
/// directly, no `PluginInstanceHandle`/real wasm component needed — so these run on every
/// CI/dev machine, unlike `//#region 🔖️IoRouterPostTurnRelay` below. Unchanged from before the
/// `WasmPluginRuntime` deletion — never depended on it.
async fn io_dialect(kind: &str, standard: &str, subset: &str) -> semio_framework_artifact_reference::ArtifactDialect {
    semio_framework_artifact_reference::ArtifactDialect { artifact_kind: kind.to_string(), standard: standard.to_string(), subset: subset.to_string() }
}

/// 🎯️ The fixture EVERY test in this region shares — TWO mock plugins:
/// - `"stdio"` owns `framework.io.binary@raw/*` (the binary carrier) `->` `s.stdio.gif@87a/*` at
///   `Exact` fidelity, and declares a sniff.
/// - `"gif"` owns TWO hops: `s.stdio.gif@87a/*` `->` `s.stdio.gif@89a/*` (the 87a-to-89a
///   migration, `Canonical` fidelity, no sniff) AND a DIRECT `framework.io.binary@raw/*` `->`
///   `s.stdio.gif@89a/*` shortcut at `Lossy` fidelity (with a sniff) — a real alternate route
///   from the carrier straight to 89a, deliberately weaker so `route_prefers_higher_minimum_
///   fidelity` below has something genuine to prefer AGAINST.
///
/// This is also the literal fixture `🧪️w1d-io-router-parity.ts` (this ticket's folder) builds
/// through the TS `IoEntryGraph` — both sides must resolve `binary@raw/* -> gif@89a/*` to the
/// SAME 2-hop route via `stdio`'s `Exact` hop then `gif`'s `Canonical` migration hop, per
/// `📓️w1-d-report.md`.
async fn io_router_w1d_fixture_entries() -> Vec<(&'static str, semio_framework::io_schema::IoEntryDescriptor)> {
    let binary_raw = io_dialect("framework.io.binary", "raw", "*").await;
    let gif_87a = io_dialect("s.stdio.gif", "87a", "*").await;
    let gif_89a = io_dialect("s.stdio.gif", "89a", "*").await;
    vec![
        ("stdio", semio_framework::io_schema::IoEntryDescriptor { from: binary_raw.clone(), into: gif_87a.clone(), fidelity: semio_framework::io_schema::IoFidelity::Exact, sniffs: true }),
        ("gif", semio_framework::io_schema::IoEntryDescriptor { from: gif_87a, into: gif_89a.clone(), fidelity: semio_framework::io_schema::IoFidelity::Canonical, sniffs: false }),
        ("gif", semio_framework::io_schema::IoEntryDescriptor { from: binary_raw, into: gif_89a, fidelity: semio_framework::io_schema::IoFidelity::Lossy, sniffs: true }),
    ]
}

/// 🏗️ `IoRouter::register_plugin`'s io-entries merge, without needing a real
/// `PluginInstanceHandle` — builds the SAME `BTreeMap<IoEntryKey, IoEntryRoute>` shape
/// directly from `(owner, descriptor)` rows, inserted in WHATEVER order `rows` lists them.
async fn build_io_entry_graph(rows: &[(&'static str, semio_framework::io_schema::IoEntryDescriptor)]) -> BTreeMap<IoEntryKey, IoEntryRoute> {
    let mut graph = BTreeMap::new();
    for (owner, descriptor) in rows {
        let key: IoEntryKey = (descriptor.from.clone(), descriptor.into.clone());
        graph.entry(key).or_insert(IoEntryRoute { owner: (*owner).to_string(), fidelity: descriptor.fidelity, sniffs: descriptor.sniffs });
    }
    graph
}

/// 🎯️ "Register two mock plugins in both orders" — the ticket's own determinism proof
/// requirement. `fixture()` order is `stdio, gif, gif`; `reversed` is the exact reverse. Both
/// graphs, and both resolved routes, must be byte-identical.
#[semio_framework_async_macros::async_test]
async fn io_router_route_is_deterministic_across_load_order() {
    let forward = io_router_w1d_fixture_entries().await;
    let mut reversed = forward.clone();
    reversed.reverse();
    let graph_forward = build_io_entry_graph(&forward).await;
    let graph_reversed = build_io_entry_graph(&reversed).await;
    assert_eq!(graph_forward, graph_reversed, "the merged graph itself must not depend on registration order");

    let binary_raw = io_dialect("framework.io.binary", "raw", "*").await;
    let gif_89a = io_dialect("s.stdio.gif", "89a", "*").await;
    let route_forward = resolve_io_route(&graph_forward, &binary_raw, &gif_89a, 3).expect("forward-order route resolves");
    let route_reversed = resolve_io_route(&graph_reversed, &binary_raw, &gif_89a, 3).expect("reversed-order route resolves");
    assert_eq!(route_forward, route_reversed, "the resolved route must not depend on registration order");
    assert_eq!(route_forward.hops.len(), 2, "the winning route is the 2-hop stdio->gif87a->gif89a path, not the 1-hop lossy shortcut");
}

/// ⚖️ Proves the ranking rule's FIRST tie-break: highest minimum fidelity beats fewest hops.
/// The 1-hop `binary->gif89a` shortcut (Lossy) loses to the 2-hop `binary->gif87a->gif89a`
/// path (min fidelity Canonical) even though it has fewer hops.
#[semio_framework_async_macros::async_test]
async fn io_router_route_prefers_higher_minimum_fidelity_over_fewer_hops() {
    let graph = build_io_entry_graph(&io_router_w1d_fixture_entries().await).await;
    let binary_raw = io_dialect("framework.io.binary", "raw", "*").await;
    let gif_89a = io_dialect("s.stdio.gif", "89a", "*").await;
    let route = resolve_io_route(&graph, &binary_raw, &gif_89a, 3).expect("route resolves");
    assert_eq!(route.fidelity, semio_framework::io_schema::IoFidelity::Canonical);
    assert_eq!(route.hops.len(), 2);
    assert_eq!(route.hops[0].from, binary_raw);
    assert_eq!(route.hops[1].into, gif_89a);
}

/// 🌉️ `max_hops` bound is honored: clamped to 1, only the direct (Lossy) shortcut is reachable.
#[semio_framework_async_macros::async_test]
async fn io_router_route_respects_max_hops() {
    let graph = build_io_entry_graph(&io_router_w1d_fixture_entries().await).await;
    let binary_raw = io_dialect("framework.io.binary", "raw", "*").await;
    let gif_89a = io_dialect("s.stdio.gif", "89a", "*").await;
    let route = resolve_io_route(&graph, &binary_raw, &gif_89a, 1).expect("1-hop route resolves");
    assert_eq!(route.hops.len(), 1);
    assert_eq!(route.fidelity, semio_framework::io_schema::IoFidelity::Lossy);
}

/// 🔒️ `route_reenters_calling_plugin` — the pure predicate behind `run_io`'s guard. A route
/// with NO hop owned by the caller is safe (`None`); a route where the caller owns even ONE
/// hop is refused, naming that hop.
#[semio_framework_async_macros::async_test]
async fn io_router_run_io_reentrancy_guard_predicate() {
    let graph = build_io_entry_graph(&io_router_w1d_fixture_entries().await).await;
    let binary_raw = io_dialect("framework.io.binary", "raw", "*").await;
    let gif_89a = io_dialect("s.stdio.gif", "89a", "*").await;
    let route = resolve_io_route(&graph, &binary_raw, &gif_89a, 3).expect("route resolves");
    assert_eq!(route_reenters_calling_plugin(&graph, &route, "norm"), None, "a plugin owning neither hop is safe");
    let hop = route_reenters_calling_plugin(&graph, &route, "stdio").expect("stdio owns the first hop of this route");
    assert_eq!(hop.0, &binary_raw);
    assert_eq!(hop.1, &io_dialect("s.stdio.gif", "87a", "*").await);
    let hop = route_reenters_calling_plugin(&graph, &route, "gif").expect("gif owns the second hop of this route");
    assert_eq!(hop.1, &gif_89a);
}

/// 🧯️ A duplicate `(from, into)` claimed by a DIFFERENT plugin than the first registration is a
/// typed conflict — mirrors `io::io_mechanism`'s own `duplicate_entry_is_a_typed_error` law for
/// the OLD graph's `IoRouteConflict`, generalized to the NEW `IoEntryRouteConflict`. Exercises
/// `io_entries_conflict` directly — the SAME function `register_plugin` calls — so this proves
/// the real preflight rule, not a re-derivation of it, without needing a live wasm component.
#[semio_framework_async_macros::async_test]
async fn io_router_register_plugin_rejects_conflicting_io_entry_ownership() {
    let graph = build_io_entry_graph(&[(
        "stdio",
        semio_framework::io_schema::IoEntryDescriptor { from: io_dialect("framework.io.binary", "raw", "*").await, into: io_dialect("s.stdio.gif", "87a", "*").await, fidelity: semio_framework::io_schema::IoFidelity::Exact, sniffs: true },
    )])
    .await;

    let same_plugin_reclaim =
        vec![semio_framework::io_schema::IoEntryDescriptor { from: io_dialect("framework.io.binary", "raw", "*").await, into: io_dialect("s.stdio.gif", "87a", "*").await, fidelity: semio_framework::io_schema::IoFidelity::Exact, sniffs: true }];
    assert!(io_entries_conflict(&graph, "stdio", &same_plugin_reclaim).is_none(), "the SAME plugin reclaiming its own key must not conflict");

    let different_plugin_claim =
        vec![semio_framework::io_schema::IoEntryDescriptor { from: io_dialect("framework.io.binary", "raw", "*").await, into: io_dialect("s.stdio.gif", "87a", "*").await, fidelity: semio_framework::io_schema::IoFidelity::Lossy, sniffs: false }];
    let conflict = io_entries_conflict(&graph, "gif", &different_plugin_claim).expect("a second plugin claiming the same key must conflict");
    assert!(matches!(conflict, PluginHostError::IoEntryRouteConflict(ref detail) if detail.existing_plugin == "stdio" && detail.incoming_plugin == "gif"));
}
//#endregion 🔖️IoRouterW1d

//#region 🔖️IoRouterPostTurnRelay
#[semio_framework_async_macros::async_test]
async fn wasmtime_runtime_keeps_wrong_abi_components_isolated_by_package() {
    let runtime = WasmtimeRuntime::new(SharedEngineConfig::default(),semio_framework_job::default_now_us).await.expect("engine builds");
    let budget = Budget::original(semio_framework_value::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32_768, maximum_capacity_bytes: 262_144, maximum_release_bytes: 1_048_576, maximum_depth: 4_096 }, 1_000_000, semio_framework_job::default_now_us().unwrap_or(0), 4, 8, 4096, 1);
    for name in ["stdio", "cad"] {
        let package = PackageRef { package: PackageId(name.to_string()), hash: PackageHash([name.len() as u8; 32]) };
        let compiled = runtime.compile(&package, minimal_component_without_actor_world()).await.unwrap_or_else(|error| panic!("{name} component compiles: {error}"));
        let error = runtime.instantiate(&compiled, RuntimeActorId(1), &[], &budget).await.expect_err(&format!("{name} component does not export `reactor`/`jobs`/`checkpoint`/`describe`"));
        let _ = error;
    }
}

#[path = "../registration.rs"]
mod registration;
use registration::mock_registration;

/// 🌉️ Two mock-backed plugins (`stdio` owns `binary->gif87a`, `gif` owns `gif87a->gif89a`) register through the production `register_plugin` path into one shared router.
#[semio_framework_async_macros::async_test]
async fn io_router_registers_two_plugin_registrations() {
use semio_framework_artifact_reference::io::text::artifact_reference::{DialectCoordinateText as _};

    let router = IoRouter::new();
    let stdio_registration = mock_registration(&Arc::new(MockGuestRuntime::new().await), RuntimeActorId(200), "stdio", 3).await;
    let gif_registration = mock_registration(&Arc::new(MockGuestRuntime::new().await), RuntimeActorId(201), "gif", 4).await;
    let binary_raw = io_dialect("framework.io.binary", "raw", "*").await;
    let gif_87a = io_dialect("s.stdio.gif", "87a", "*").await;
    let gif_89a = io_dialect("s.stdio.gif", "89a", "*").await;
    router
        .register_plugin("stdio", stdio_registration, &[], &[semio_framework::io_schema::IoEntryDescriptor { from: binary_raw, into: gif_87a.clone(), fidelity: semio_framework::io_schema::IoFidelity::Exact, sniffs: false }])
        .await
        .expect("register stdio");
    router.register_plugin("gif", gif_registration, &[], &[semio_framework::io_schema::IoEntryDescriptor { from: gif_87a, into: gif_89a, fidelity: semio_framework::io_schema::IoFidelity::Canonical, sniffs: false }]).await.expect("register gif");

    let (plugins, _keys) = router.stats().await.expect("router stats");
    assert_eq!(plugins, 2, "both plugin registrations must be registered with the shared router");
}

/// 🗂️ LAW: the rows a package descriptor declares in `contributions.ioEntries` are the hops the host graph resolves, across plugins.
#[semio_framework_async_macros::async_test]
async fn io_router_holds_the_io_entries_descriptors_declare() {
    let router = IoRouter::new();
    let declared = [
        ("stdio", 210, 3, r#"{"ioEntries":[{"from":{"artifactKind":"framework.io.binary","standard":"raw","subset":"*"},"into":{"artifactKind":"s.stdio.gif","standard":"87a","subset":"*"},"fidelity":"Exact","sniffs":true}]}"#),
        ("gif", 211, 4, r#"{"ioEntries":[{"from":{"artifactKind":"s.stdio.gif","standard":"87a","subset":"*"},"into":{"artifactKind":"s.stdio.gif","standard":"89a","subset":"*"},"fidelity":"Canonical","sniffs":false}]}"#),
    ];
    for (plugin, actor, ordinal, contributions) in declared {
        let contributions: semio_framework::ContributionSet = serde_json::from_str(contributions).expect("declared contributions decode");
        let registration = mock_registration(&Arc::new(MockGuestRuntime::new().await), RuntimeActorId(actor), plugin, ordinal).await;
        router.register_plugin(plugin, registration, &[], &contributions.io_entries).await.expect("register declared entries");
    }
    let route = router.io_routes("framework.io.binary@raw/*", "s.stdio.gif@89a/*").await.expect("the declared hops resolve");
    let route: semio_framework::io_schema::IoRoute = semio_framework_pack_json::from_json_str(std::str::from_utf8(&route).expect("utf-8"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("route decodes");
    assert_eq!(route.fidelity, semio_framework::io_schema::IoFidelity::Canonical);
    assert_eq!(route.hops.iter().map(|hop| (hop.fidelity, hop.sniffs)).collect::<Vec<_>>(), vec![(semio_framework::io_schema::IoFidelity::Exact, true), (semio_framework::io_schema::IoFidelity::Canonical, false)]);
}

fn appended(tag: &str, payload: &semio_framework::io_schema::IoPayload, control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> semio_framework::io_schema::IoResult<semio_framework::io_schema::IoPayload> {
    use semio_framework::io_schema::{IoError, IoOutcome, IoPayload};
    control.checkpoint().map_err(IoError::from_value_error)?;
    let IoPayload::Text(text) = payload else { panic!("the hops of this law carry text") };
    Ok(IoOutcome::clean(IoPayload::Text(format!("{text}>{tag}"))))
}

/// 🚇️ LAW: a plugin that asks for a route starting with its own hop gets it once its turn has returned, through the hub into the
/// target plugin, each hop executing its run function; while its call is still in flight the same route is refused before any hop
/// runs, and a failing hop completes the request with a fault without running a later one.
#[semio_framework_async_macros::async_test]
async fn io_router_runs_a_requesters_own_route_after_its_turn_returned() {
    use semio_framework::io_schema::{IoEntryDescriptor, IoFidelity, IoPayload};
    use semio_framework::kernel::{Effect, Event, RequestId, RequestOutcome};
    use semio_framework_artifact_reference::io::text::artifact_reference::DialectCoordinateText as _;
    use semio_os_kernel::io::io_mechanism::IoRunControl;
    type Run = fn(&IoPayload, &mut IoRunControl<'_, '_>) -> semio_framework::io_schema::IoResult<IoPayload>;
    let hops: [(&str, &str, &str, Run); 3] = [
        ("puzzle", "s.puzzle.puzzle3d@1/*", "s.stdio.mesh@1/*", |payload, control| appended("mesh", payload, control)),
        ("stdio", "s.stdio.mesh@1/*", "s.stdio.drawing@1/*", |payload, control| appended("drawing", payload, control)),
        ("draw", "s.stdio.drawing@1/*", "s.draw.drawing@1/*", |payload, control| appended("draw", payload, control)),
    ];
    let router = IoRouter::new();
    let mut registrations = Vec::new();
    for (index, (plugin, from, into, _)) in hops.iter().enumerate() {
        let registration = mock_registration(&Arc::new(MockGuestRuntime::new().await), RuntimeActorId(220 + index as u64), plugin, 10 + index as u8).await;
        registrations.push((registration, *plugin));
        let parse = |coordinate: &str| semio_framework_artifact_reference::ArtifactDialect::parse_coordinate(coordinate).expect("coordinate");
        router.register_plugin(plugin, registration, &[], &[IoEntryDescriptor { from: parse(from), into: parse(into), fidelity: IoFidelity::Exact, sniffs: false }]).await.expect("register hop");
    }
    let calls = std::sync::Mutex::new(Vec::new());
    let execute = |failing: Option<&'static str>| {
        let (calls, hops, registrations) = (&calls, &hops, &registrations);
        move |registration: PluginRegistration, kind: &'static str, input: Vec<u8>| {
            assert_eq!(kind, "semio.io-run");
            let input: serde_json::Value = serde_json::from_slice(&input).expect("job input");
            let owner = registrations.iter().find(|(candidate, _)| *candidate == registration).expect("a registered plugin").1;
            calls.lock().expect("call log").push(owner);
            let payload: IoPayload = semio_framework_pack_json::from_json_str(&input["payload"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("job payload");
            let run = hops.iter().find(|hop| input["source"] == hop.1).expect("a registered hop").3;
            std::future::ready(if failing == Some(owner) {
                Err(PluginHostError::Plugin(format!("{owner} refused the payload")))
            } else {
                Ok(semio_framework_pack_json::to_json_string(&semio_framework_test_original_snapshot_owners::run_entry(run, &payload).expect("hop runs").value).into_bytes())
            })
        }
    };
    let payload = semio_framework_pack_json::to_json_string(&IoPayload::Text("model".to_string())).into_bytes();
    let effect = Effect::IoRun { req: RequestId(7), source: "s.puzzle.puzzle3d@1/*".to_string(), target: "s.draw.drawing@1/*".to_string(), payload: payload.clone() };

    router.run_io_with(Some("puzzle"), "s.puzzle.puzzle3d@1/*", "s.draw.drawing@1/*", payload, execute(None)).await.expect_err("an in-flight requester cannot run its own hop");
    assert!(calls.lock().expect("call log").is_empty(), "a refused route runs no hop");

    let Some(Event::Completed { req: RequestId(7), result: RequestOutcome::Ok(bytes) }) = router.settle_effect_with(&effect, execute(None)).await else { panic!("the returned turn's route completes") };
    let answer: IoPayload = semio_framework_pack_json::from_json_str(std::str::from_utf8(&bytes).expect("utf-8"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("payload");
    assert_eq!(answer, IoPayload::Text("model>mesh>drawing>draw".to_string()));
    assert_eq!(std::mem::take(&mut *calls.lock().expect("call log")), vec!["puzzle", "stdio", "draw"]);

    let Some(Event::Completed { result: RequestOutcome::Err(_), .. }) = router.settle_effect_with(&effect, execute(Some("stdio"))).await else { panic!("a failing hop completes the request with a fault") };
    assert_eq!(*calls.lock().expect("call log"), vec!["puzzle", "stdio"], "no hop runs after a failed one");
}

fn refusing_driver() -> Result<semio_plugin_host_wake::GuestRelayWakeDriver, semio_framework_value::ValueError> {
    Err(semio_framework_value::ValueError::invariant("self-routed compose never reaches its driver"))
}

fn compose_key() -> Vec<u8> {
    let key = semio_os_kernel::io::IoKey {
        artifact_kind: "s.stdio.step".to_string(),
        standard: "ap214".to_string(),
        subset: "*".to_string(),
        direction: semio_os_kernel::io::IoDirection::Export,
        format_kind: "s.cad".to_string(),
        format_standard: "1".to_string(),
        format_subset: "*".to_string(),
    };
    semio_framework_pack_json::to_json_string(&key).into_bytes()
}

fn compose_dialects() -> Vec<(semio_framework_artifact_reference::ArtifactDialect, Vec<semio_framework_artifact_reference::ArtifactDialect>)> {
    vec![(
        semio_framework_artifact_reference::ArtifactDialect { artifact_kind: "s.cad".to_string(), standard: "1".to_string(), subset: "*".to_string() },
        vec![semio_framework_artifact_reference::ArtifactDialect { artifact_kind: "s.stdio.step".to_string(), standard: "ap214".to_string(), subset: "*".to_string() }],
    )]
}

/// 🧬️ `IoRouter::compose` refuses to route back into the calling plugin itself, before any dispatch.
#[semio_framework_async_macros::async_test]
async fn io_router_compose_still_refuses_to_route_back_into_the_calling_plugin() {
    let router = IoRouter::new();
    let mock = Arc::new(MockGuestRuntime::new().await);
    let registration = mock_registration(&mock, RuntimeActorId(203), "cad", 6).await;
    router.register_plugin("cad", registration, &compose_dialects(), &[]).await.expect("register cad");

    let error = router.compose("cad", &compose_key(), b"sources", &refusing_driver).await.expect_err("a plugin routing to its own key must be refused, not dispatched");
    assert!(error.to_string().contains("routing to itself"), "unexpected message: {error}");
}
//#endregion 🔖️IoRouterPostTurnRelay

#[test]
fn host_error_layout_matches_language_neutral_budget() {
    let oracle: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/⚠️error-layout/🔣️.json")).expect("language-neutral error layout budget");
    let host_bytes = size_of::<PluginHostError>();
    let turn_bytes = size_of::<TurnFault>();
    assert!(host_bytes <= oracle["maximumHostErrorInlineBytes"].as_u64().expect("host budget") as usize);
    assert!(turn_bytes <= oracle["maximumTurnFaultInlineBytes"].as_u64().expect("turn budget") as usize);
}
