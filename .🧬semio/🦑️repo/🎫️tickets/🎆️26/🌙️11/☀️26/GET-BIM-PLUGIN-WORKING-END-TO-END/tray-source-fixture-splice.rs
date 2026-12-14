// 🌀️ Exercise after the WC occurrence, retaining read, revision and levels.
{
    use super::{OriginalStraightTraySource,OriginalStraightTrayWeld,OriginalTrayTriangleStep};
    let mut tray=OriginalStraightTraySource::default();
    assert!((0..(1<<20)).any(|_| caller.turn(one,|cx| {
        basin_turn_budget(cx)?; Ok(tray.step(&read,revision,0,&levels,cx))
    }).expect("Tray source turn").expect("Tray source")));
    let identity=basin_turns!(cx,tray.identity_step(&read,revision,0,cx)).expect("Tray identity");
    assert_eq!((identity.0,identity.1,identity.2),("mep-tray-living","Living Lighting Tray","st-ground"));
    assert_eq!(basin_turns!(cx,tray.section_step(&read,revision,0,cx)),Some([0.1,0.05]));
    assert_eq!(basin_turns!(cx,tray.axis_point_step(&read,revision,0,0,cx)),Some([5.5,2.5,2.6]));
    assert_eq!(basin_turns!(cx,tray.axis_point_step(&read,revision,0,1,cx)),Some([8.0,2.5,2.6]));
    for index in 0..12 {
        let step=caller.turn(one,|cx| {
            basin_turn_budget(cx)?; Ok(tray.triangle_step(&read,revision,0,index,cx))
        }).expect("Tray triangle turn").expect("Tray triangle");
        assert!(matches!(step,OriginalTrayTriangleStep::Triangle(_)));
    }
    let done=caller.turn(one,|cx| {
        basin_turn_budget(cx)?; Ok(tray.triangle_step(&read,revision,0,12,cx))
    }).expect("Tray end turn").expect("Tray end");
    assert!(matches!(done,OriginalTrayTriangleStep::Done));
    let mut weld=Some(basin_turns!(cx,OriginalStraightTrayWeld::new(&tray,&read,revision,0,cx)).expect("Tray weld"));
    assert!((0..(1<<20)).any(|_| caller.turn(one,|cx| {
        basin_turn_budget(cx)?; Ok(weld.as_mut().unwrap().step(&tray,&read,revision,0,cx))
    }).expect("Tray weld turn").expect("Tray weld")));
    assert_eq!(caller.turn(one,|cx| Ok(weld.as_ref().unwrap().extent(&read,revision,0,cx)))
        .expect("Tray extent turn").expect("Tray extent"),Some([8,12]));
    for (index,expected) in [(0,[5.5,2.55,2.575]),(7,[5.5,2.55,2.625])] {
        let point=basin_turns!(cx,weld.as_ref().unwrap().point_step(&read,revision,0,index,cx)).expect("Tray point");
        for (a,b) in point.into_iter().zip(expected) {assert!((a-b).abs()<1e-10);}
    }
    while weld.is_some() {caller.retirement_turn(grant,|cx| Ok(OriginalStraightTrayWeld::close_slot(&mut weld,&read,cx)))
        .expect("Tray weld close turn").expect("Tray weld close");}
    retire_sweep_states!(tray);
}
