use semio_s_artifact_bim_model_bim::editor::bim::fixture::{room, Rig};
use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::ToolEvent;
use semio_s_artifact_bim_model_move_storey::editor::bim::clipboard::{self, place, placeable, Clipping};
use semio_s_artifact_bim_model_move_storey::editor::bim::commands::clipboard_actions::targets_of;
use semio_s_artifact_bim_model_move_storey::editor::bim::commands::flip_openings::flipped;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::dispatch_context::BimDispatchCtx;
use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::apply_model_mutation;
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{Axis, HostSide, RailingHost};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::{ModelSnapshot, Railing, Stair};

const CASES: &str = include_str!("../../🧫️fixtures/🔣️.json");
const STAIR: &str = include_str!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🧗️create-stair/✅️adds-a-straight-flight/🦠️mutation/🔣️.json");
const RAILING: &str = include_str!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🛤️create-railing/✅️adds/🦠️mutation/🔣️.json");

fn record<T: semio_framework_value::FromValue>(mutation: &str, field: &str) -> T {
    let text = serde_json::from_str::<serde_json::Value>(mutation).expect("the fixture is JSON")[field].to_string();
    semio_framework_pack_json::from_json_str(&text, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("the record decodes")
}

fn railed() -> ModelSnapshot {
    let mut model = room();
    model.materials.cold_insert("m-steel".into(), model.materials.values().next().expect("a material").clone());
    model.stairs.cold_insert("s-host".into(), Stair { storey: "st-ground".into(), ..record(STAIR, "stair") });
    let host = RailingHost { element: "s-host".into(), side: HostSide::Left, edge: 0, inset: 0.05 };
    model.railings.cold_insert("rl-hosted".into(), Railing { storey: "st-ground".into(), path: Vec::new(), host: Some(host), ..record(RAILING, "railing") });
    model
}

fn cases(group: &str) -> Vec<serde_json::Value> {
    serde_json::from_str::<serde_json::Value>(CASES).expect("the fixture is JSON")[group].as_array().expect("a case list").clone()
}

fn texts(value: &serde_json::Value) -> Vec<String> {
    value.as_array().expect("a list").iter().map(|item| item.as_str().expect("a text").to_string()).collect()
}

fn pair(value: &serde_json::Value) -> [f64; 2] {
    [value[0].as_f64().expect("x"), value[1].as_f64().expect("y")]
}

fn new_walls(before: &ModelSnapshot, after: &ModelSnapshot) -> Vec<(String, [f64; 2], [f64; 2])> {
    after.walls.iter().filter(|(id, _)| !before.walls.contains_key(*id)).map(|(_, wall)| {
        let Axis::Line { start, end } = &wall.axis else { panic!("a straight wall") };
        (wall.storey.clone(), [start.x, start.y], [end.x, end.y])
    }).collect()
}

fn applied(before: &ModelSnapshot, clipping: &Clipping, vector: [f64; 2], storeys: &[String]) -> ModelSnapshot {
    let targets: Vec<Option<String>> = if storeys.is_empty() { vec![None] } else { storeys.iter().cloned().map(Some).collect() };
    let placed = place(before, clipping, vector, &targets, "case").expect("the copies fit");
    assert_eq!(placed.targets.len(), targets.len() * clipping.ids.len(), "every copy ends up selected");
    placed.mutations.iter().fold(before.clone(), |model, mutation| apply_model_mutation(&model, mutation).expect("a placed mutation applies"))
}

#[semio_framework_async_macros::async_test]
async fn placements_stand_where_the_fixture_says_and_survive_the_clipboard_text() {
    for case in cases("placements") {
        let before = room();
        let clipping = Clipping::of(&before, &texts(&case["select"])).expect("something to copy");
        let parsed = Clipping::parse(&clipping.text()).expect("the clipboard text reads back");
        for clipping in [&clipping, &parsed] {
            let mut found = new_walls(&before, &applied(&before, clipping, pair(&case["vector"]), &texts(&case["storeys"])));
            let mut wanted: Vec<_> = case["walls"].as_array().expect("walls").iter().map(|wall| (wall["storey"].as_str().expect("storey").to_string(), pair(&wall["start"]), pair(&wall["end"]))).collect();
            found.sort_by(|a, b| a.0.cmp(&b.0));
            wanted.sort_by(|a, b| a.0.cmp(&b.0));
            assert_eq!(found, wanted, "{}", case["name"]);
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn the_openings_of_a_copied_wall_come_with_it() {
    let before = room();
    let clipping = Clipping::of(&before, &["w-south".to_string()]).expect("a wall");
    let after = applied(&before, &clipping, [0.0, 0.0], &["st-first".to_string()]);
    let hosted = before.openings.values().filter(|opening| opening.host == "w-south").count();
    assert_eq!(after.openings.len(), before.openings.len() + hosted);
}

#[semio_framework_async_macros::async_test]
async fn the_storeys_of_a_copy_are_the_listed_or_the_ranged_ones() {
    let model = room();
    let clipping = Clipping::of(&model, &["w-south".to_string()]).expect("a wall");
    for case in cases("targets") {
        assert_eq!(targets_of(&model, &clipping, &texts(&case["storeys"]), case["range"].as_str().expect("range")), texts(&case["targets"]), "{case}");
    }
}

#[semio_framework_async_macros::async_test]
async fn a_selection_without_placed_elements_is_refused() {
    for case in cases("refusals") {
        assert_eq!(placeable(&room(), &texts(&case["select"])).err(), case["code"].as_str(), "{case}");
    }
}

#[semio_framework_async_macros::async_test]
async fn the_paste_tool_puts_the_clipboard_at_every_press_until_escape() {
    let mut rig = Rig::plan("paste", room());
    clipboard::keep(Clipping::of(&rig.snapshot, &["w-south".to_string()]).expect("a wall"));
    let before = rig.snapshot.clone();
    rig.mv(0.0, 10.0);
    assert!(!rig.preview.marks.is_empty(), "the ghost follows the pointer");
    let step = rig.down(0.0, 10.0);
    assert!(!step.mutations.is_empty() && step.pick.is_some());
    assert_eq!(new_walls(&before, &rig.snapshot), vec![("st-ground".to_string(), [0.0, 10.0], [8.0, 10.0])]);
    assert!(!rig.down(0.0, 14.0).mutations.is_empty(), "a second press pastes again");
    assert_eq!(rig.send(ToolEvent::Escape).arm.as_deref(), Some("select"));
}

#[semio_framework_async_macros::async_test]
async fn a_flip_without_an_axis_steps_through_the_four_orientations() {
    let mut rig = Rig::plan("window", room());
    rig.down(4.0, 0.0);
    let id = rig.snapshot.openings.keys().last().expect("a placed window").clone();
    let placed = rig.snapshot.clone();
    for case in cases("flips") {
        let mut model = placed.clone();
        for state in case["states"].as_array().expect("states") {
            let mutation = flipped(&model, &id, case["axis"].as_str().expect("axis")).expect("a window turns");
            model = apply_model_mutation(&model, &mutation).expect("a flip applies");
            assert_eq!([model.openings[&id].flip_hand, model.openings[&id].flip_facing], [state[0] == true, state[1] == true], "{case}");
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn an_action_on_the_selection_never_reaches_a_hidden_element() {
    let model = room();
    for case in cases("visible") {
        let mut ctx = BimDispatchCtx { window_kind: plan::WINDOW_KIND_ID.into(), ..BimDispatchCtx::default() };
        ctx.plan.hidden_elements = texts(&case["hidden"]);
        ctx.plan.isolated_elements = texts(&case["isolated"]);
        assert_eq!(clipboard::visible(&model, &ctx, &texts(&case["ids"])), texts(&case["visible"]), "{case}");
    }
}

#[semio_framework_async_macros::async_test]
async fn a_hosted_railing_follows_a_copied_host_and_never_leaves_it_behind() {
    for case in cases("hosted") {
        let before = railed();
        let clipping = Clipping::of(&before, &texts(&case["select"])).expect("something to copy");
        let targets: Vec<Option<String>> = texts(&case["storeys"]).into_iter().map(Some).collect();
        let targets = if targets.is_empty() { vec![None] } else { targets };
        let placed = place(&before, &clipping, [0.0, 0.0], &targets, "case");
        if let Some(code) = case["code"].as_str() {
            assert_eq!(placed.err(), Some(code), "{case}");
            continue;
        }
        let after = placed.expect("the copies fit").mutations.iter().fold(before.clone(), |model, mutation| apply_model_mutation(&model, mutation).expect("a placed mutation applies"));
        let (_, railing) = after.railings.iter().find(|(id, _)| !before.railings.contains_key(*id)).expect("a copied railing");
        let wanted = match case["host"].as_str().expect("host") {
            "copy" => after.stairs.iter().find(|(id, _)| !before.stairs.contains_key(*id)).map(|(id, _)| id.clone()).expect("a copied stair"),
            host => host.to_string(),
        };
        assert_eq!(railing.host.as_ref().map(|host| host.element.as_str()), Some(wanted.as_str()), "{case}");
    }
}

#[test]
fn a_hidden_opening_and_an_opening_of_a_hidden_wall_are_not_acted_on() {
    let model = room();
    let (id, host) = model.openings.iter().map(|(id, opening)| (id.clone(), opening.host.clone())).next().expect("an opening");
    for (hidden, reached) in [(Vec::new(), true), (vec![id.clone()], false), (vec![host], false)] {
        let mut ctx = BimDispatchCtx { window_kind: plan::WINDOW_KIND_ID.into(), ..BimDispatchCtx::default() };
        ctx.plan.hidden_elements = hidden.clone();
        assert_eq!(!clipboard::visible(&model, &ctx, std::slice::from_ref(&id)).is_empty(), reached, "{hidden:?}");
    }
}
