use super::*;
use semio_framework_job::{OriginalJobFixtureCaller,OperationId,Generation};
use semio_framework_value::retained_clone::RetainedCloneGrant;

fn rectangle() -> Frame {
    let mut frame=Frame::new(0,0);
    frame.base=[[1.5,-1.,0.],[2.5,-1.,0.],[2.5,1.,0.],[1.5,1.,0.]];
    frame.vector=[0.,0.,0.];frame.dims=[std::f64::consts::FRAC_PI_2,0.,1.];frame.tail[3]=3;
    frame
}

#[test]
fn quarter_rectangle_is_closed_and_matches_independent_chord_volume() {
    let frame=rectangle();let vertices=(0..16).map(|i|revolve_rectangle_output(&frame,i,3,16).unwrap()).collect::<Vec<_>>();
    let triangles=(16..44).map(|i|revolve_rectangle_output(&frame,i,3,16).unwrap().map(|n|n as usize)).collect::<Vec<_>>();
    let mut edges=std::collections::BTreeMap::new();let mut volume=0.;
    for [a,b,c] in triangles {for (u,v) in [(a,b),(b,c),(c,a)]{let e=edges.entry((u.min(v),u.max(v))).or_insert((0,0));e.0+=1;e.1+=if u<v{1}else{-1};}volume+=dot(vertices[a],cross(vertices[b],vertices[c]))/6.;}
    assert!(edges.values().all(|edge|*edge==(2,0)));assert!((volume-6.).abs()<1e-10);
}

#[test]
fn crossing_and_zero_or_full_turn_refuse_before_output() {
    let mut frame=rectangle();frame.vector=[2.,0.,0.];assert!(revolve_rectangle_output(&frame,0,3,16).is_err());
    let mut frame=rectangle();frame.dims[0]=0.;assert!(revolve_rectangle_output(&frame,0,3,16).is_err());
    frame.dims[0]=std::f64::consts::TAU;assert!(revolve_rectangle_output(&frame,0,3,16).is_err());
}

fn stock()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:4096}}
fn turn_grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:32768,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<20,maximum_depth:4096}}
fn now()->Option<u64>{Some(1)}

#[test]
fn real_output_page_waits_for_original_capacity_and_cancels_before_commit() {
    let request=super::super::tests::request(4);
    let mut caller=OriginalJobFixtureCaller::admit(OperationId(request.identity.operation),Generation(request.identity.generation),stock(),now,u64::MAX,1<<20);
    let mut cursor=GeometryPreparationCursor::new(request).unwrap();
    let pages=(request.limits.depth+1).div_ceil(FRAME_PAGE_SLOTS);
    cursor.frames=Some((0..pages).map(|_|Box::new([Frame::new(0,0);FRAME_PAGE_SLOTS])).collect());
    cursor.write_frame(request.limits.depth,rectangle());cursor.phase=PreparationPhase::Projecting;cursor.primitive=4;
    for _ in 0..2 {caller.turn(turn_grant(),|cx|{assert!(cursor.advance_revolve_output(&mut PreparationTurn{identity:&request.identity,cx}).unwrap());Ok(())}).unwrap();}
    assert!(cursor.emission_pending);assert_eq!(cursor.emitted,0);
    let denied=RetainedCloneGrant{maximum_capacity_bytes:0,..turn_grant()};
    caller.turn(denied,|cx|{assert!(cursor.advance_revolve_output(&mut PreparationTurn{identity:&request.identity,cx}).unwrap());Ok(())}).unwrap();
    assert!(cursor.emission_pending);assert_eq!(cursor.emitted,0);assert_eq!(cursor.points.as_ref().unwrap().len(),0);
    for _ in 0..32 {if cursor.emitted>0{break}caller.turn(turn_grant(),|cx|{assert!(cursor.advance_revolve_output(&mut PreparationTurn{identity:&request.identity,cx}).unwrap());Ok(())}).unwrap();}
    assert_eq!(cursor.emitted,1);assert_eq!(cursor.points.as_ref().unwrap().len(),1);assert!(cursor.result_bytes>0);
    caller.cancel().cancel_now();
    caller.turn(turn_grant(),|cx|{assert!(cursor.advance_revolve_output(&mut PreparationTurn{identity:&request.identity,cx}).unwrap());Ok(())}).unwrap();
    assert_eq!(cursor.phase,PreparationPhase::Cancelling);assert_eq!(cursor.emitted,1);
    let pages=cursor.points.as_mut().unwrap();pages.begin_close();
    for _ in 0..128 {if pages.terminal_is_empty(){break}caller.turn(stock(),|cx|cx.with_original_retirement(|cx|{pages.close(&mut PreparationTurn{identity:&request.identity,cx}).unwrap();Ok(())})).unwrap();}
    assert!(pages.terminal_is_empty());cursor.points=None;cursor.frames=None;caller.retire(stock());
}
