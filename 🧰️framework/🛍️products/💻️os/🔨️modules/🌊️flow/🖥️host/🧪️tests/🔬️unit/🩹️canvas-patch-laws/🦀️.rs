/// 🩹️ Canvas patch laws: after any sequence of edits the patched canvas holds what a fresh projection of the same document holds.
const CANVAS_PATCH_LAWS: &str = include_str!("🧫️fixtures/🔣️.json");

#[cfg(not(target_arch = "wasm32"))]
fn assert_canvas_equals_projection(host: &FlowHost, at: &str) {
    let mut fresh = FlowHost::from_host_snapshot(host.host_snapshot.clone());
    fresh.set_neuron_kind_infos_json(&test_kind_infos_json());
    let shown = |host: &FlowHost| host.dag.graph.host_snapshot.nodes.iter().map(|node| (node.id.clone(), format!("{:?}", node.kind))).collect::<std::collections::BTreeMap<_, _>>();
    assert_eq!(shown(host), shown(&fresh), "{at}");
    fresh.retire_cold();
}

#[cfg(not(target_arch = "wasm32"))]
fn apply_canvas_patch_op(host: &mut FixtureRegistryHost, note: &str, added: &mut Vec<String>, op: &str, argument: &serde_json::Value) {
    match op {
        "slider" => host.set_slider_value("slider", argument.as_f64().expect("value")),
        "type" => host.set_note_text(note, argument.as_str().expect("text")),
        "addSlider" => added.push(host.add_widget(&format!(r#"{{"kind":"inputSlider","label":"Added","value":{},"min":0.0,"max":10.0,"step":1.0}}"#, argument.as_f64().expect("value")), 40.0, 320.0).expect("added")),
        "removeAdded" => {
            if let Some(id) = added.pop() {
                let _ = host.remove_widget(&id);
            }
        }
        "connectAdded" => {
            if let Some(id) = added.last() {
                let _ = host.connect(id, "add");
            }
        }
        "undo" => {
            host.undo();
        }
        "redo" => {
            host.redo();
        }
        "collapse" => {
            host.collapse_selection(&["slider".into(), "add".into()]).expect("collapsed");
        }
        "explode" => {
            let cluster = host.host_snapshot.widgets.iter().find(|widget| matches!(widget, Widget::Cluster { .. })).map(|widget| widget_id_for(widget).to_string()).expect("cluster");
            host.explode_cluster(&cluster).expect("exploded");
        }
        "theme" => host.set_canvas_theme_dark(argument.as_u64() == Some(1)),
        "select" => host.set_selection(&["slider".into()]),
        other => panic!("unknown operation {other}"),
    }
    host.evaluate_internal();
    settle_baseline(host);
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn a_patched_canvas_equals_a_fresh_projection_after_every_fixture_sequence() {
    let laws: serde_json::Value = serde_json::from_str(CANVAS_PATCH_LAWS).expect("laws");
    for sequence in laws["sequences"].as_array().expect("sequences") {
        let mut host = host_with_test_bridge();
        let note = host.add_widget(&format!(r#"{{"kind":"inputNote","text":"{}"}}"#, laws["note"]["first"].as_str().expect("note")), 0.0, 200.0).expect("note");
        let mut added = Vec::new();
        for (step, op) in sequence["ops"].as_array().expect("ops").iter().enumerate() {
            apply_canvas_patch_op(&mut host, &note, &mut added, op[0].as_str().expect("op"), &op[1]);
            assert_canvas_equals_projection(&host, &format!("{} step {step}", sequence["name"]));
        }
        let slider = host.host_snapshot.widgets.iter().find_map(|widget| match widget {
            Widget::InputSlider { id, value, .. } if id == "slider" => Some(*value),
            _ => None,
        });
        assert_eq!(slider, sequence["expect"]["slider"].as_f64(), "{}", sequence["name"]);
        host.retire_cold();
    }
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn a_patched_canvas_equals_a_fresh_projection_after_seeded_random_edits() {
    let laws: serde_json::Value = serde_json::from_str(CANVAS_PATCH_LAWS).expect("laws");
    let mut state = laws["seed"].as_u64().expect("seed") as u32;
    let mut next = move |bound: u32| {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state % bound
    };
    let mut host = host_with_test_bridge();
    let note = host.add_widget(r#"{"kind":"inputNote","text":"a"}"#, 0.0, 200.0).expect("note");
    let mut added = Vec::new();
    for step in 0..laws["randomSteps"].as_u64().expect("steps") {
        let op = ["slider", "type", "addSlider", "removeAdded", "connectAdded", "undo", "redo", "theme"][next(8) as usize];
        let argument = match op {
            "type" => serde_json::Value::from("a".repeat(next(5) as usize + 1)),
            "theme" => serde_json::Value::from(next(2)),
            _ => serde_json::Value::from(next(10)),
        };
        if op == "removeAdded" && added.is_empty() {
            continue;
        }
        apply_canvas_patch_op(&mut host, &note, &mut added, op, &argument);
        assert_canvas_equals_projection(&host, &format!("seeded step {step} {op}"));
    }
    host.retire_cold();
}
