
fn test_tab(id:&str)->DockStackTab { DockStackTab {window_id:id.into(),window_kind_id:id.into(),template_id:None,corner:WindowStackCorner::TopLeft} }
fn drag(id:&str)->DockDragState { DockDragState {payload:DockDragPayload{kind:DockDragKind::Tab,window_id:id.into(),window_kind_id:id.into(),template_id:None,source_path:vec![0],tab_index:0,ghost_label:id.into()},x:0.0,y:0.0,drop_zone:None} }
#[test]
fn steady_view_reuses_only_exact_unchanged_inputs() {
 let mut owner=shell_owned::ShellDockState::default();*owner.dock=dock();
 let bounds=Rect::new(-13.0,11.0,240.0,90.0);owner.resolve_dock_view(bounds);
 let first=owner.dock_view_identity().unwrap();assert!(owner.matches_dock_view_at(first,bounds));
 for _ in 0..10 {owner.resolve_dock_view(bounds);assert_eq!(owner.dock_view_identity(),Some(first));assert!(owner.matches_dock_view_at(first,bounds));}
 let moved=Rect::new(-12.0,11.0,240.0,90.0);assert!(!owner.matches_dock_view_at(first,moved));
 owner.resolve_dock_view(moved);assert!(!owner.matches_dock_view_at(first,moved));let moved_id=owner.dock_view_identity().unwrap();
 owner.dock.apply_split_drag_with_origin(&Vec::new(),0,20.0,240.0,&[1.0,3.0,2.0]);assert!(!owner.matches_dock_view_at(moved_id,moved));
 owner.resolve_dock_view(moved);let split_id=owner.dock_view_identity().unwrap();assert_ne!(split_id,moved_id);
 owner.dock.mobile=true;assert!(!owner.matches_dock_view_at(split_id,moved));owner.resolve_dock_view(moved);
 let mobile_id=owner.dock_view_identity().unwrap();*owner.dock_drag=Some(drag("draw"));assert!(!owner.matches_dock_view_at(mobile_id,moved));
 owner.resolve_dock_view(moved);let drag_id=owner.dock_view_identity().unwrap();assert!(owner.matches_dock_view_at(drag_id,moved));
 owner.dock_drag.as_mut().unwrap().x=12.0;assert!(!owner.matches_dock_view_at(drag_id,moved));
 owner.resolve_dock_view(moved);let moved_drag=owner.dock_view_identity().unwrap();owner.resolve_dock_view(moved);assert_eq!(owner.dock_view_identity(),Some(moved_drag));
}
#[test]
fn failed_input_issuance_never_reuses() {
 let mut owner=shell_owned::ShellDockState::default();let bounds=Rect::new(0.0,0.0,10.0,10.0);
 owner.dock.force_exhaustion_for_test();owner.resolve_dock_view(bounds);let first=owner.dock_view_identity().unwrap();
 assert!(!owner.matches_dock_view_at(first,bounds));owner.resolve_dock_view(bounds);assert_ne!(owner.dock_view_identity(),Some(first));
}
#[cfg(feature="owner_field_check")]
fn caller_cannot_replace_private_view() { let mut owner=shell_owned::ShellDockState::default();owner.dock_view=todo!(); }
#[cfg(feature="owner_borrow_check")]
fn published_snapshot_cannot_change_while_borrowed() {
 let mut owner=ResolvedDockView::new(dock(),Rect::new(0.0,0.0,0.0,0.0));let (view,_)=owner.snapshot();
 owner.publish(dock(),Rect::new(1.0,2.0,3.0,4.0),None);let _=view.stack_body_on_path(Rect::new(0.0,0.0,1.0,1.0),&[]);
}

#[test]
fn reused_and_refreshed_views_match_real_render_derivation() {
 let mut owner=shell_owned::ShellDockState::default();
 owner.dock.root=DockNode::Row(vec![(DockNode::Stack{windows:vec![test_tab("draw"),test_tab("other")],active:"draw".into()},1.0),(DockNode::Stack{windows:vec![test_tab("spare")],active:"spare".into()},2.0)]);
 owner.dock.active_window_id=Some("draw".into());
 let bounds=Rect::new(1.0,2.0,300.0,200.0);
 for mobile in [false,true] { if owner.dock.mobile!=mobile {owner.dock.mobile=mobile;}
  for id in [None,Some("other"),Some("draw")] {
   *owner.dock_drag=id.map(drag);
   let expected=owner.dock.render_view(owner.dock_drag.as_ref().map(|value|&value.payload));
   owner.resolve_dock_view(bounds);let stamp=owner.dock_view_identity().unwrap();
   for path in [&[][..],&[0],&[1],&[2]] {
    assert_eq!(owner.resolved_dock_view().0.stack_body_on_path(bounds,path).map(|(_,active,body)|(active,body)),expected.stack_body_on_path(bounds,path).map(|(_,active,body)|(active,body)));
   }
   owner.resolve_dock_view(bounds);assert_eq!(owner.dock_view_identity(),Some(stamp));
  }
 }
}
