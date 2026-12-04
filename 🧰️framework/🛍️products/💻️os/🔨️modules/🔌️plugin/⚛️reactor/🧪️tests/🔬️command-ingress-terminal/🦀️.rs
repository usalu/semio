use semio_framework_test_fixtures::fixture_path;

/// 📖️ The reactor turn module tree, read at run time from the manifest folder of the hosting crate instead of embedded.
fn turn_source() -> String {
    semio_plugin_test_support::read_module_tree_source(&fixture_path!("../../../../⚛️reactor/🔄️turn/🦀️.rs")).expect("the reactor turn module tree reads")
}

#[test]
fn accepted_final_page_completes_without_a_follow_up_turn() {
    let cursor = semio_framework::kernel::CommandPageCursor { owner: 7, generation: 11, command_index: 0, command_count: 1, instance: 13, seq: 17, kind: 19, page_index: 0, page_count: 1, item_count: 0, metadata: 0 };

    assert!(matches!(
        super::terminal_command_ingress(cursor, None),
        semio_framework::kernel::CommandIngressStatus::CommandComplete(terminal)
            if terminal.owner == 7 && terminal.page_index == 1
    ));
}

#[test]
fn accepted_final_page_preserves_a_terminal_fault() {
    let cursor = semio_framework::kernel::CommandPageCursor { owner: 7, generation: 11, command_index: 0, command_count: 1, instance: 13, seq: 17, kind: 19, page_index: 0, page_count: 1, item_count: 0, metadata: 0 };

    assert!(matches!(
        super::terminal_command_ingress(cursor, Some(b"rejected".to_vec())),
        semio_framework::kernel::CommandIngressStatus::Fault { cursor: terminal, fault }
            if terminal.page_index == 1 && fault == b"rejected"
    ));
}

/// 🔎️ The number of call sites of `callee(` in `source` and how many of them are awaited at the closing parenthesis.
fn call_sites(source: &str, callee: &str) -> (usize, usize) {
    let mut total = 0;
    let mut awaited = 0;
    for (start, _) in source.match_indices(callee) {
        let mut depth = 1usize;
        let mut end = start + callee.len();
        for (offset, byte) in source[end..].bytes().enumerate() {
            match byte {
                b'(' => depth += 1,
                b')' => depth -= 1,
                _ => {}
            }
            if depth == 0 {
                end += offset + 1;
                break;
            }
        }
        total += 1;
        awaited += usize::from(source[end..].starts_with(".await"));
    }
    (total, awaited)
}

#[test]
fn async_actor_poll_awaits_exchange_and_render_work() {
    let source = turn_source();
    let start = source.find("pub async fn poll_kernel<").expect("native kernel poll");
    let end = source[start..].find("}\n").map(|offset| start + offset).expect("poll implementation boundary");
    assert!(source[start..end].contains("poll_kernel_output(runtime, state, events, command_page, cold_pair_page, budget, |_| Ok(()), |result, ()| result, identity,cx).await"), "the poll entry awaits the paid turn with its retained state");
    let (exchanges, awaited_exchanges) = call_sites(&source, "plugin_exchange_turn(");
    assert!(exchanges >= 2 && exchanges == awaited_exchanges, "every command exchange of the turn is awaited: {awaited_exchanges}/{exchanges}");
    let (renders, awaited_renders) = call_sites(&source, "plugin_render_surface(");
    assert!(renders >= 1 && renders == awaited_renders, "every surface render of the turn is awaited: {awaited_renders}/{renders}");
    assert!(!source.contains("resolve_ready(semio_plugin_runtime_exchange"));
    assert!(!source.contains("resolve_ready(semio_plugin_runtime_ops::ops_surface_render"));
    assert!(!source.contains("resolve_ready(plugin_exchange_turn"));
}

/// 🧷️ Render-time pending effects (an editor's reconcile `SpawnJob`) carry their owning instance into admission, so the job's
/// completion dirties that instance's windows instead of an unbound job finishing without a repaint.
#[test]
fn pending_effects_are_admitted_under_their_owning_instance() {
    let source = turn_source();
    assert!(source.contains("plugin_drive_pending_effects(runtime, &mut |instance, effect| push_admitted_effect(&mut effects, instance, effect),"));
}

/// 🧫️ The shared drain contract both twins read. The TS half lives in
/// `📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧫️fixtures/command-ingress-drain.json`.
fn drain_contract() -> serde_json::Value {
    serde_json::from_str(include_str!("../../../../📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧪️tests/🧫️fixtures/command-ingress-drain.json")).expect("drain contract parses")
}

#[doc(hidden)]
pub fn cursor(page_index: u32, page_count: u32) -> semio_framework::kernel::CommandPageCursor {
    semio_framework::kernel::CommandPageCursor { owner: 7, generation: 11, command_index: 0, command_count: 1, instance: 13, seq: 17, kind: 19, page_index, page_count, item_count: 0, metadata: 0 }
}

#[test]
fn a_turn_that_still_owns_an_ingress_never_answers_idle() {
    let contract = drain_contract();
    assert_eq!(contract["reactorStatuses"]["ownedTurnNeverIdle"], serde_json::Value::Bool(true));

    let owned = semio_plugin_reactor_turn::command_ingress_while_owned(semio_framework::kernel::CommandIngressStatus::Idle, Some(cursor(2, 5)));
    assert!(matches!(&owned, semio_framework::kernel::CommandIngressStatus::CommandPending(pending) if pending.page_index == 2 && pending.seq == 17), "an owner that advanced nothing this turn is still an owner: {owned:?}");

    let unowned = semio_plugin_reactor_turn::command_ingress_while_owned(semio_framework::kernel::CommandIngressStatus::Idle, None);
    assert!(matches!(unowned, semio_framework::kernel::CommandIngressStatus::Idle), "and with no owner, idle stays the honest answer");

    for already in [
        semio_framework::kernel::CommandIngressStatus::PageAccepted(cursor(0, 2)),
        semio_framework::kernel::CommandIngressStatus::CommandComplete(cursor(1, 1)),
        semio_framework::kernel::CommandIngressStatus::Backpressure(cursor(0, 1)),
        semio_framework::kernel::CommandIngressStatus::Fault { cursor: cursor(0, 1), fault: b"named".to_vec() },
    ] {
        let kept = semio_plugin_reactor_turn::command_ingress_while_owned(already.clone(), Some(cursor(0, 1)));
        assert_eq!(format!("{kept:?}"), format!("{already:?}"), "a turn that already said something keeps saying it");
    }
}

#[test]
fn every_admitted_command_page_leaves_the_turn_with_a_named_status() {
    let contract = drain_contract();
    let named = contract["reactorStatuses"]["unownedPageFault"].as_str().expect("fault code declared").to_string();
    let source = turn_source();
    let start = source.find("async fn admit_page<").expect("the page admission chain");
    let end = source[start..].find("async fn admit_presence_page<").map(|offset| start + offset).expect("the chain ends where the presence arm begins");
    let chain = &source[start..end];
    let terminal = chain.rfind("} else {").expect("the admission chain has a terminal else, so no page can fall out of it unremarked");

    assert!(chain.contains(&named), "the chain names the drop it used to perform silently");
    assert!(chain[terminal..].contains(&named), "the terminal else is the arm that names the unowned page");
    assert!(chain.contains("Some(CommandIngressOwner::GenericAssembly { .. }) => self.loan.take_state()"), "the assembly arm takes only an assembly owner");
    assert!(!chain.contains("retained.take()"), "the assembly arm no longer takes-and-drops every other owner shape");
}
