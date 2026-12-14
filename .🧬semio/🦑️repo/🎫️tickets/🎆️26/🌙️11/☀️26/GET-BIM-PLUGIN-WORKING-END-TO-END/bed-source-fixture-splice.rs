// 🛏️ Splice into the existing paid House fixture while read, revision, levels,
// caller, one, grant, and sweep_turns remain in scope.
{
    use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::{
        OriginalFamilyCuboidSource, OriginalHostedComponentSource, OriginalMultiCuboidComponentWeld, OriginalWallBands,
    };
    let mut child_bands = OriginalWallBands::default();
    assert!((0..(1 << 19)).any(|_| caller.turn(one, |cx| Ok(child_bands.step(&read, revision, cx))).expect("child bed bands turn").expect("child bed bands")));
    let mut child_place = OriginalHostedComponentSource::default();
    assert!((0..(1 << 19)).any(|_| caller.turn(one, |cx| Ok(child_place.step(&read, revision, 1, &levels, &child_bands, cx))).expect("child bed placement turn").expect("child bed placement")));
    let placement = sweep_turns!(cx, child_place.placement_step(&read, revision, 1, cx)).expect("child bed placement");
    assert!(!placement.mirrored);
    for (a, b) in placement.position.into_iter().zip([8.5, 4.5725, 0.0]) { assert!((a-b).abs() < 1e-10); }
    let mut child_source = OriginalFamilyCuboidSource::default();
    assert!((0..(1 << 19)).any(|_| caller.turn(one, |cx| Ok(child_source.step(&read, revision, 1, cx))).expect("child bed evaluator turn").expect("child bed evaluator")));
    assert_eq!(sweep_turns!(cx, child_source.count_step(&read, revision, 1, cx)), Some(3));
    let expected = [
        ([-0.45,0.0,0.1],[0.9,1.9,0.25]),
        ([-0.45,0.0,0.1],[0.9,0.06,0.9]),
        ([-0.41,0.06,0.35],[0.82,1.8,0.22]),
    ];
    for (i,(corner,size)) in expected.into_iter().enumerate() {
        let cuboid = sweep_turns!(cx, child_source.cuboid_at_step(&read, revision, 1, i, cx)).expect("child bed cuboid");
        for (a,b) in cuboid.corner.into_iter().zip(corner) { assert!((a-b).abs()<1e-10); }
        for (a,b) in cuboid.size.into_iter().zip(size) { assert!((a-b).abs()<1e-10); }
        assert_eq!(cuboid.offset,[0.0;3]);
    }
    let mut child_weld = Some(sweep_turns!(cx, OriginalMultiCuboidComponentWeld::new(&child_source, &child_place, &read, revision, 1, cx)).expect("child bed weld"));
    assert!((0..(1 << 20)).any(|_| caller.turn(one, |cx| Ok(child_weld.as_mut().unwrap().step(&child_source, &child_place, &read, revision, 1, cx))).expect("child bed weld turn").expect("child bed weld step")));
    assert_eq!(caller.turn(one, |cx| Ok(child_weld.as_ref().unwrap().extent(&read, revision, 1, cx))).expect("child bed extent turn").expect("child bed extent"), Some([22,36]));
    while child_weld.is_some() {
        caller.retirement_turn(grant, |cx| Ok(OriginalMultiCuboidComponentWeld::close_slot(&mut child_weld, &read, cx))).expect("child bed weld close turn").expect("child bed weld close");
    }
    while !child_bands.terminal_is_empty() {
        caller.retirement_turn(grant, |cx| Ok(child_bands.close_step(cx))).expect("child bed bands close turn").expect("child bed bands close");
    }
}
