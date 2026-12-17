
#[test]
fn resumable_solver_matches_synchronous_at_every_restart() {
 let dock=dock();let bounds=Rect::new(-13.0,11.0,240.0,90.0);
 for separator in [0.0,6.0,200.0] { for path in [&[][..],&[0,18],&[1],&[1,0],&[1,1],&[2],&[3],&[2,0],&[1,usize::MAX]] {
  let expected=candidate::solve_dock_path(&dock.root,bounds,path,separator);
  let (actual,alloc)=allocations(||{
   let mut probe=candidate::DockPathProbe::new(&dock.root,bounds,path,separator);let mut turns=0usize;
   loop {
    assert!(matches!(probe.step(||Ok::<bool,()>(false)).unwrap(),candidate::DockProbeStep::Blocked));
    assert!(probe.step(||Err::<bool,_>("payment")).is_err());
    turns+=1;assert!(turns<1000);
    match probe.step(||Ok::<bool,()>(true)).unwrap(){candidate::DockProbeStep::Pending=>{},candidate::DockProbeStep::Complete(value)=>break value,candidate::DockProbeStep::Blocked=>panic!("paid")}
   }
  });
  assert_eq!(alloc,0);assert_eq!(actual.map(|v|v.1),expected.map(|v|v.1));
  assert_eq!(actual.map(|v|v.0 as *const _),expected.map(|v|v.0 as *const _));
 }}
}
#[test]
fn large_sibling_set_and_unusual_weights_are_unbounded_and_exact() {
 let root=DockNode::Row((0..1500).map(|i|(leaf("leaf"), match i%7 {0=>f32::NAN,1=>f32::INFINITY,2=>-5.0,3=>0.0,4=>f32::MAX,_=>1.0})).collect());
 let bounds=Rect::new(-20.0,4.0,52.0,8.0);let path=[1499];
 let expected=candidate::solve_dock_path(&root,bounds,&path,0.0);
 let mut probe=candidate::DockPathProbe::new(&root,bounds,&path,0.0);let mut payments=0;
 let actual=loop {match probe.step(||{payments+=1;Ok::<bool,()>(true)}).unwrap(){candidate::DockProbeStep::Pending=>{},candidate::DockProbeStep::Complete(v)=>break v,_=>unreachable!()}};
 assert!(payments>3000);assert_eq!(actual.map(|v|v.1),expected.map(|v|v.1));
}

#[test]
fn finite_rounding_and_new_probe_after_split_match_synchronous_geometry() {
 let root=DockNode::Row((0..1000).map(|i|(leaf("leaf"), ((i%97)+1) as f32/17.0)).collect());
 let bounds=Rect::new(1.0,2.0,333.0,22.0);
 for target in [0,13,500,999] {let path=[target];let expected=candidate::solve_dock_path(&root,bounds,&path,0.0).unwrap().1;
  let mut probe=candidate::DockPathProbe::new(&root,bounds,&path,0.0);
  let actual=loop{match probe.step(||Ok::<bool,()>(true)).unwrap(){candidate::DockProbeStep::Pending=>{},candidate::DockProbeStep::Complete(Some(v))=>break v.1,_=>panic!("invalid")}};
  assert_eq!(actual,expected);
 }
 let mut dock=dock();let path=[1,1];
 let old={let mut probe=candidate::DockPathProbe::new(&dock.root,bounds,&path,0.0);loop{match probe.step(||Ok::<bool,()>(true)).unwrap(){candidate::DockProbeStep::Pending=>{},candidate::DockProbeStep::Complete(Some(v))=>break v.1,_=>panic!("invalid")}}};
 dock.apply_split_drag_with_origin(&Vec::new(),0,20.0,333.0,&[1.0,3.0,2.0]);
 let expected=candidate::solve_dock_path(&dock.root,bounds,&path,0.0).unwrap().1;
 let mut probe=candidate::DockPathProbe::new(&dock.root,bounds,&path,0.0);
 let actual=loop{match probe.step(||Ok::<bool,()>(true)).unwrap(){candidate::DockProbeStep::Pending=>{},candidate::DockProbeStep::Complete(Some(v))=>break v.1,_=>panic!("invalid")}};
 assert_ne!(old,actual);assert_eq!(actual,expected);
}

#[test]
fn full_bleed_stack_body_matches_normal_and_maximized_paths() {
 let bounds=Rect::new(8.0,9.0,-12.0,25.0);let mut dock=dock();
 for max in [None,Some(vec![1,1]),Some(vec![1,0]),Some(vec![1,usize::MAX])] {
  dock.maximized_stack=max;
  for path in [&[][..],&[1],&[1,0],&[1,1],&[2],&[1,usize::MAX]] {
   let expected=dock.stack_body_on_path(bounds,path);
   let (actual,alloc)=allocations(||{let mut probe=candidate::DockStackBodyProbe::new(&dock,bounds,path);
    loop {assert!(matches!(probe.step(||Ok::<bool,()>(false)).unwrap(),candidate::DockBodyProbeStep::Blocked));
     match probe.step(||Ok::<bool,()>(true)).unwrap(){candidate::DockBodyProbeStep::Pending=>{},candidate::DockBodyProbeStep::Complete(v)=>break v,_=>panic!("paid")}}
   });
   assert_eq!(alloc,0);assert_eq!(actual.map(|(_,active,body)|(active,body)),expected.map(|(_,active,body)|(active,body)));
  }
 }
}
