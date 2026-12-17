
#[test]
fn actual_plan_identity_is_stable_when_unchanged_and_rejects_mutation() {
 let mut owner=shell_owned::ShellDockState::default();*owner.dock=dock();let bounds=Rect::new(-13.0,11.0,240.0,90.0);
 owner.resolve_dock_view(bounds);let mut atlas=FontAtlas;let theme=Theme;let labels=std::collections::HashMap::new();
 owner.plan_dock_view(bounds,&theme,&labels,&mut atlas);let stamp=owner.dock_plan_identity(bounds).unwrap();
 let before=owner.dock_window_plan.clone();assert!(format!("{:?}",owner.dock_window_plan).starts_with('['));owner.plan_dock_view(bounds,&theme,&labels,&mut atlas);
 assert_eq!(owner.dock_plan_identity(bounds),Some(stamp));assert_eq!(*owner.dock_window_plan,before);
 owner.dock_window_plan.clear();assert!(!owner.matches_dock_plan_at(stamp,bounds));
 owner.plan_dock_view(bounds,&theme,&labels,&mut atlas);let renewed=owner.dock_plan_identity(bounds).unwrap();assert_ne!(renewed,stamp);
 owner.dock.apply_split_drag_with_origin(&Vec::new(),0,20.0,240.0,&[1.0,3.0,2.0]);assert!(!owner.matches_dock_plan_at(renewed,bounds));
}
#[test]
fn plan_rejects_stale_bounds_and_unowned_spawned_mutation() {
 let mut owner=shell_owned::ShellDockState::default();*owner.dock=dock();let bounds=Rect::new(1.0,2.0,30.0,40.0);
 owner.resolve_dock_view(bounds);owner.plan_dock_view(bounds,&Theme,&std::collections::HashMap::new(),&mut FontAtlas);let stamp=owner.dock_plan_identity(bounds).unwrap();
 assert!(!owner.matches_dock_plan_at(stamp,Rect::new(2.0,2.0,30.0,40.0)));
 *owner.dock_window_plan=vec![("spawned".into(),bounds)];assert!(!owner.matches_dock_plan_at(stamp,bounds));assert!(owner.dock_plan_identity(bounds).is_none());
}
#[cfg(feature="owner_field_check")]
fn caller_cannot_replace_private_view() { let mut owner=shell_owned::ShellDockState::default();owner.dock_view=todo!(); }
#[cfg(feature="owner_borrow_check")]
fn published_snapshot_cannot_change_while_borrowed() {
 let mut owner=ResolvedDockView::new(dock(),Rect::new(0.0,0.0,0.0,0.0));let (view,_)=owner.snapshot();
 owner.publish(dock(),Rect::new(1.0,2.0,3.0,4.0),None);let _=view.stack_body_on_path(Rect::new(0.0,0.0,1.0,1.0),&[]);
}
