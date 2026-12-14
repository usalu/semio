// 🪑️ Private geometry fixture splice: run while read, revision, levels,
// caller, one, grant, basin_turn_budget and basin_turns are still in scope.
{
    use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::{
        OriginalFamilyCuboidSource,OriginalFreeComponentSource,OriginalMultiCuboidComponentWeld,
    };
    let mut light_authoring=None;
    let mut light_labels=None;
    let labels=(0..(1<<20)).find_map(|_| {
        family_epoch+=1;
        caller.turn(one,|cx| {
            basin_turn_budget(cx)?;
            cx.bind_original_source_epoch(family_epoch)?;
            Ok(held.original_mut().unwrap().next_lighting_family_authoring_issued(
                &read,revision,kitchen_family.as_ref().unwrap(),kitchen_body.as_ref().unwrap(),kitchen_product.as_ref().unwrap(),kitchen_overrides.as_ref().unwrap(),
                &mut light_authoring,&mut light_labels,cx))
        }).expect("Lamp labels turn").expect("Lamp labels")
    });
    assert_eq!(labels,Some([2254,2255,2256]));
    let mut light_family=None;
    assert_eq!(basin_turns!(cx,held.original_mut().unwrap().lighting_family_type_issued(
        &read,light_labels.as_ref().unwrap(),&mut light_family,cx)),Some(2258));
    let mut lamp_place=OriginalFreeComponentSource::default();
    assert!((0..(1<<20)).any(|_| caller.turn(one,|cx| {
        basin_turn_budget(cx)?;
        Ok(lamp_place.step(&read,revision,8,&levels,cx))
    }).expect("Lamp placement turn").expect("Lamp placement")));
    let placement=basin_turns!(cx,lamp_place.placement_step(&read,revision,8,cx)).expect("Lamp frame");
    assert_eq!(placement.position,[5.5,2.5,2.6]);
    assert_eq!(placement.yaw,0.0);
    assert!(!placement.mirrored);
    let mut lamp_source=OriginalFamilyCuboidSource::default();
    assert!((0..(1<<20)).any(|_| caller.turn(one,|cx| {
        basin_turn_budget(cx)?;
        Ok(lamp_source.step(&read,revision,8,cx))
    }).expect("Lamp family turn").expect("Lamp family")));
    assert_eq!(basin_turns!(cx,lamp_source.count_step(&read,revision,8,cx)),Some(2));
    let expected=[([-0.006,-0.006,-0.5],[0.012,0.012,0.5]),([-0.2,-0.2,-0.68],[0.4,0.4,0.18])];
    for (index,(corner,size)) in expected.into_iter().enumerate() {
        let cuboid=basin_turns!(cx,lamp_source.cuboid_at_step(&read,revision,8,index,cx)).expect("Lamp cuboid");
        for (a,b) in cuboid.corner.into_iter().zip(corner) {assert!((a-b).abs()<1e-10);}
        for (a,b) in cuboid.size.into_iter().zip(size) {assert!((a-b).abs()<1e-10);}
        assert_eq!(cuboid.offset,[0.0;3]);
    }
    let mut lamp_weld=Some(basin_turns!(cx,OriginalMultiCuboidComponentWeld::new(&lamp_source,&lamp_place,&read,revision,8,cx)).expect("Lamp weld"));
    assert!((0..(1<<20)).any(|_| caller.turn(one,|cx| {
        basin_turn_budget(cx)?;
        Ok(lamp_weld.as_mut().unwrap().step(&lamp_source,&lamp_place,&read,revision,8,cx))
    }).expect("Lamp weld turn").expect("Lamp weld")));
    assert_eq!(caller.turn(one,|cx| Ok(lamp_weld.as_ref().unwrap().extent(&read,revision,8,cx))).expect("Lamp extent turn").expect("Lamp extent"),Some([16,24]));
    // Continue with the light fixture mesh, body and occurrence while the source and weld are retained.
    while lamp_weld.is_some() {
        caller.retirement_turn(grant,|cx| Ok(OriginalMultiCuboidComponentWeld::close_slot(&mut lamp_weld,&read,cx))).expect("Lamp weld close turn").expect("Lamp weld close");
    }
    assert!((0..(1<<19)).any(|_| caller.retirement_turn(grant,|cx| Ok(
        super::OriginalFamilyAuthoringSource::close_slot(&mut light_authoring,&read,revision,8,cx)
    )).expect("Lamp authoring close turn").expect("Lamp authoring close")));
    retire_sweep_states!(light_family,light_labels);
    retire_sweep_states!(lamp_source,lamp_place);
}
