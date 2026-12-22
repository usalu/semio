#[cfg(not(target_arch = "wasm32"))]
fn assert_numeric_preview_transport() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../✏️s/🔌️plugins/🌊️flow/🧩️extensions/🧮️math/🧪️tests/🧫️fixtures/⏱️retained-math/🔣️.json")).unwrap();
    let transport:serde_json::Value=serde_json::from_str(include_str!("../../🧫️fixtures/⏱️cold-preview/📡️transport.json")).unwrap();
    let add = fixture["rows"].as_array().unwrap().iter().find(|row| row["id"] == transport["mathCase"]).unwrap();
    let a = add["input"]["a"]["value"].as_f64().unwrap();
    let params = serde_json::json!({"b": add["input"]["b"]}).to_string();
    let expected = add["output"]["sum"]["value"].as_f64().unwrap();
    let mut source = host_with_test_bridge();
    source.set_slider_value("slider", a);
    source.set_neuron_params("add", &params).unwrap();
    let mut session = FlowEvalSession::new();
    prepare_fixture_window(&mut session);
    while session.tick_cold(&mut source, None) {}
    let preview = source.preview_text();
    assert_eq!(preview.parse::<f64>().unwrap_or_else(|error| panic!("source preview {preview:?}: {error}; eval {}", source.last_eval_json)), expected);
    let eval = session.scene_eval_json_for_snapshot(&source.host_snapshot, &source.kind_infos).expect("settled source must attest its own scene");
    let mut canvas = FixtureRegistryHost::new(host_with_test_fixture(), FixtureOperatorFamily::Math);
    canvas.set_slider_value("slider", a);
    canvas.set_neuron_params("add", &params).unwrap();
    assert!(canvas.apply_eval_outputs_json(&eval).unwrap());
    let encoded:serde_json::Value=serde_json::from_str(&eval).unwrap();
    let reordered=format!(r#"{{"version":1,"channels":{},"source":{{"seeds":{},"tree":{}}},"generation":{}}}"#,encoded["channels"],encoded["source"]["seeds"],encoded["source"]["tree"],encoded["generation"]);
    assert!(canvas.apply_eval_outputs_json(&reordered).unwrap(),"object key order cannot change source identity");
    settle_baseline(&mut canvas);
    let preview = canvas.preview_text();
    assert_eq!(preview.parse::<f64>().unwrap_or_else(|error| panic!("canvas preview {preview:?}: {error}; eval {eval}")), expected);
    let mut same=source.host_snapshot.clone();same.camera.x+=1.0;
    for widget in &mut same.widgets{if let Widget::OutputPreview{preview,..}=widget{std::mem::replace(preview,Dictionary::new()).retire_cold();}}
    canvas.resync_host_snapshot_from_scene(same);
    assert_eq!(canvas.preview_text().parse::<f64>().unwrap(),expected,"camera-only resync preserves the preview");
    let mut incoming=host_with_test_fixture();incoming.set_slider_value("slider",a+1.0);incoming.set_neuron_params("add",&params).unwrap();
    canvas.resync_host_snapshot_from_scene(incoming.host_snapshot.clone());
    incoming.retire_cold();
    assert_eq!(canvas.preview_text(),"—", "changed scene clears the old preview before another completion");
    assert!(!canvas.apply_eval_outputs_json(&eval).unwrap(), "an old completion must not overwrite an edited canvas");
    assert!(canvas.eval_baseline_snapshot().is_none(), "display proof must not establish an evaluator baseline");
    let clear=session.scene_eval_json_for_snapshot(&canvas.host_snapshot,&canvas.kind_infos).unwrap();
    assert!(serde_json::from_str::<serde_json::Value>(&clear).unwrap()["channels"].is_null());
    let mut malformed:serde_json::Value=serde_json::from_str(&eval).unwrap();
    malformed["channels"]["add"].as_object_mut().unwrap().remove("in");
    let mut clean=FixtureRegistryHost::new(host_with_test_fixture(),FixtureOperatorFamily::Math);
    clean.set_slider_value("slider",a);clean.set_neuron_params("add",&params).unwrap();
    assert!(!clean.apply_eval_outputs_json(&malformed.to_string()).unwrap());
    malformed["channels"]["add"]["in"]=serde_json::json!({"invalid":[]});
    assert!(!clean.apply_eval_outputs_json(&malformed.to_string()).unwrap());
    assert!(!clean.apply_eval_outputs_json(r#"{"version":{"in":{},"out":{}}}"#).unwrap());
    clean.retire_cold();
    for case in transport["cases"].as_array().unwrap(){
        if case["generation"]=="different"{
            let generation=session.flow_extension_generation();
            assert!(funded(FIXTURE_SESSION_GRANT,|effect|session.invalidate_for_flow_extension_registry(generation.wrapping_add(1),effect)).unwrap().unwrap().0);
            let clear=session.scene_eval_json_for_snapshot(&source.host_snapshot,&source.kind_infos).unwrap();
            assert!(serde_json::from_str::<serde_json::Value>(&clear).unwrap()["channels"].is_null());
            let mut target=FixtureRegistryHost::new(host_with_test_fixture(),FixtureOperatorFamily::Math);
            target.set_slider_value("slider",a);target.set_neuron_params("add",&params).unwrap();
            assert!(target.apply_eval_outputs_json(&eval).unwrap());
            assert!(target.apply_eval_outputs_json(&clear).unwrap());
            assert_eq!(target.preview_text(),"—");
            assert!(!canvas.apply_eval_outputs_json(&clear).unwrap(),"stale clear must not affect another source");
            target.retire_cold();
            continue;
        }
        let mut candidate=FixtureRegistryHost::new(host_with_test_fixture(),FixtureOperatorFamily::Math);
        candidate.set_slider_value("slider",if case["seed"]=="different"{a+1.0}else{a});
        candidate.set_neuron_params("add",if case["scene"]=="different"{r#"{"b":{"$schema":"number","value":4}}"#}else{&params}).unwrap();
        let accepted=candidate.apply_eval_outputs_json(&eval).unwrap();
        assert_eq!(accepted,case["accepted"].as_bool().unwrap(),"{}",case["id"]);
        assert_eq!(candidate.eval_baseline_snapshot().is_some(),case["baseline"].as_bool().unwrap());
        if let Some(expected)=case["preview"].as_f64(){assert_eq!(candidate.preview_text().parse::<f64>().unwrap(),expected);}
        candidate.retire_cold();
    }
    session.retire_cold();
    canvas.retire_cold();
    source.retire_cold();
}
