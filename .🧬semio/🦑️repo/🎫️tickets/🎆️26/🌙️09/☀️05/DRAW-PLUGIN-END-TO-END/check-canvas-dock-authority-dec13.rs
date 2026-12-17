
#[test]
fn steady_plan_unconditionally_republishes_and_invalidates_identity() {
 let dock=dock();let bounds=Rect::new(-13.0,11.0,240.0,90.0);let path=[1,1];let mut owner=shell_owned::ShellDockState::default();
 owner.publish_dock_view(dock.render_view(None),bounds);
 let first=owner.dock_view_identity().unwrap();let before=owner.resolved_dock_view().0.stack_body_on_path(bounds,&path).unwrap().2;
 owner.publish_dock_view(dock.render_view(None),bounds);
 let after=owner.resolved_dock_view().0.stack_body_on_path(bounds,&path).unwrap().2;
 assert_eq!(before,after);assert!(!owner.matches_dock_view(first));assert_ne!(owner.dock_view_identity(),Some(first));
}
#[test]
fn same_rect_mobile_and_no_drag_still_allow_split_geometry_change() {
 let mut committed=dock();let bounds=Rect::new(-13.0,11.0,240.0,90.0);let path=[1,1];
 let before=committed.render_view(None).stack_body_on_path(bounds,&path).unwrap().2;
 let mobile=committed.mobile;
 committed.apply_split_drag_with_origin(&Vec::new(),0,20.0,240.0,&[1.0,3.0,2.0]);
 let after=committed.render_view(None).stack_body_on_path(bounds,&path).unwrap().2;
 assert_eq!(committed.mobile,mobile);assert_ne!(before,after);
}
#[test]
fn same_rect_mobile_and_no_drag_still_allow_active_window_change() {
 let mut committed=dock();let bounds=Rect::new(0.0,0.0,100.0,100.0);let path=[1,1];
 let before=committed.render_view(None).stack_body_on_path(bounds,&path).unwrap().1.to_string();
 if let DockNode::Row(rows)=&mut committed.root {if let DockNode::Column(children)=&mut rows[1].0 {if let DockNode::Stack{active,..}=&mut children[1].0 {*active="other".into();}}}
 let after=committed.render_view(None).stack_body_on_path(bounds,&path).unwrap().1.to_string();
 assert_ne!(before,after);
}
#[cfg(feature="owner_field_check")]
fn caller_cannot_replace_private_view() { let mut owner=shell_owned::ShellDockState::default();owner.dock_view=todo!(); }
#[cfg(feature="owner_borrow_check")]
fn published_snapshot_cannot_change_while_borrowed() {
 let mut owner=ResolvedDockView::new(dock(),Rect::new(0.0,0.0,0.0,0.0));let (view,_)=owner.snapshot();
 owner.publish(dock(),Rect::new(1.0,2.0,3.0,4.0));let _=view.stack_body_on_path(Rect::new(0.0,0.0,1.0,1.0),&[]);
}

#[test]
fn published_identity_remains_valid_before_pending_committed_split_is_republished() {
 let mut owner=shell_owned::ShellDockState::default();owner.dock=dock();
 let bounds=Rect::new(-13.0,11.0,240.0,90.0);let path=[1,1];
 owner.publish_dock_view(owner.dock.render_view(None),bounds);let identity=owner.dock_view_identity().unwrap();
 let published=owner.resolved_dock_view().0.stack_body_on_path(bounds,&path).unwrap().2;
 owner.dock.apply_split_drag_with_origin(&Vec::new(),0,20.0,240.0,&[1.0,3.0,2.0]);
 let next=owner.dock.render_view(None).stack_body_on_path(bounds,&path).unwrap().2;
 assert_ne!(published,next);assert!(owner.matches_dock_view(identity));
}
