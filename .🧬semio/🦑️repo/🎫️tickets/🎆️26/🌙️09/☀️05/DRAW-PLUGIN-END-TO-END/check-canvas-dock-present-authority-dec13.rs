
#[test]
fn last_view_identity_does_not_bind_public_window_plan() {
 let mut owner=shell_owned::ShellDockState::default();*owner.dock=dock();
 let bounds=Rect::new(-13.0,11.0,240.0,90.0);owner.resolve_dock_view(bounds);let stamp=owner.dock_view_identity().unwrap();
 let old=Rect::new(1.0,2.0,100.0,80.0);let changed=Rect::new(21.0,2.0,100.0,80.0);
 owner.dock_window_plan=vec![("draw".into(),old)];assert!(owner.matches_dock_view_at(stamp,bounds));
 owner.dock_window_plan[0].1=changed;
 assert!(owner.matches_dock_view_at(stamp,bounds));assert_ne!(owner.dock_window_plan[0].1,old);
}
#[test]
fn old_supplied_bounds_can_match_after_current_recorded_bounds_move() {
 let mut owner=shell_owned::ShellDockState::default();*owner.dock=dock();
 let old=Rect::new(-13.0,11.0,240.0,90.0);owner.resolve_dock_view(old);let stamp=owner.dock_view_identity().unwrap();
 owner.dock_canvas_bounds=Rect::new(-7.0,11.0,240.0,90.0);
 assert!(owner.matches_dock_view_at(stamp,old));assert!(!owner.matches_dock_view(stamp));
}
#[cfg(feature="owner_field_check")]
fn caller_cannot_replace_private_view() { let mut owner=shell_owned::ShellDockState::default();owner.dock_view=todo!(); }
#[cfg(feature="owner_borrow_check")]
fn published_snapshot_cannot_change_while_borrowed() {
 let mut owner=ResolvedDockView::new(dock(),Rect::new(0.0,0.0,0.0,0.0));let (view,_)=owner.snapshot();
 owner.publish(dock(),Rect::new(1.0,2.0,3.0,4.0),None);let _=view.stack_body_on_path(Rect::new(0.0,0.0,1.0,1.0),&[]);
}
