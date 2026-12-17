f="C:/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🧪️tests/✍️edit-while-running/🦀️.rs"
s=open(f,encoding='utf-8').read()
old="    run_until(&mut app, &mut drivers, &mut seen, ADAPTIVE_ROUNDS, |_, _| false || false).await;\n}\n"
new='''    for _ in 0..ADAPTIVE_ROUNDS {
        let _ = pump_host_inner(&mut app, &mut drivers, 1, false, &mut 0, &mut seen, true).await;
        if app.snapshot_ref().mesh.as_ref().is_some_and(|mesh| (mesh.adaptive.target_error, mesh.adaptive.max_iterations) == (25.0, 2)) { break; }
    }
    let mesh_settings = app.snapshot_ref().mesh.clone().expect("the mesh settings");
    assert_eq!((mesh_settings.adaptive.target_error, mesh_settings.adaptive.max_iterations), (25.0, 2), "both overlapping edits are accepted while the loop runs");
    settle(&mut app, &mut drivers, &mut seen, "the restarted loop").await;
    assert!(running.iter().all(|job| !drivers.contains_key(job)), "the superseded loop is cancelled and retired");
    let panel = render(&mut app, mesh_panel::BODY_KEY);
    assert!(panel.contains("25 %") && !panel.contains("/6") && panel.contains("/2"), "the last loop runs on the last values: {panel}");
    drain(&mut drivers);
}
'''
assert s.count(old)==1
open(f,'w',encoding='utf-8').write(s.replace(old,new))
