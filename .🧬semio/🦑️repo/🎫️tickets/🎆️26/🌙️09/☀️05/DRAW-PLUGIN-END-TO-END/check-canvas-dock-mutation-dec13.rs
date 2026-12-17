
#[test]
fn exact_input_revision_survives_reads_and_invalidates_before_mutable_loan() {
 let mut owner=shell_owned::ShellDockState::default();let first=owner.committed_dock_identity().expect("native issuer");
 let _=owner.dock.mobile;let _=owner.dock.stack_body_on_path(Rect::new(0.0,0.0,10.0,10.0),&[]);
 assert_eq!(owner.committed_dock_identity(),Some(first));
 let _=&mut *owner.dock;
 assert_ne!(owner.committed_dock_identity(),Some(first));
}
#[test]
fn normal_unchanged_device_flags_preserve_input_stamp_and_changes_invalidate() {
 let mut owner=shell_owned::ShellDockState::default();let first=owner.committed_dock_identity().unwrap();
 for _ in 0..10 {let mobile=false;let coarse=false;if owner.dock.mobile != mobile {owner.dock.mobile=mobile;}if owner.dock.coarse_pointer != coarse {owner.dock.coarse_pointer=coarse;}}
 assert_eq!(owner.committed_dock_identity(),Some(first));
 if !owner.dock.mobile {owner.dock.mobile=true;}assert_ne!(owner.committed_dock_identity(),Some(first));
}
#[test]
fn source_revision_changes_before_split_or_replacement_while_publication_is_unchanged() {
 let mut owner=shell_owned::ShellDockState::default();*owner.dock=dock();
 let bounds=Rect::new(-13.0,11.0,240.0,90.0);let path=[1,1];
 let view=owner.dock.render_view(None);owner.publish_dock_view(view,bounds);
 let published=owner.resolved_dock_view().0.stack_body_on_path(bounds,&path).unwrap().2;
 let input=owner.committed_dock_identity().unwrap();let picture=owner.dock_view_identity().unwrap();
 owner.dock.apply_split_drag_with_origin(&Vec::new(),0,20.0,240.0,&[1.0,3.0,2.0]);
 assert_ne!(owner.committed_dock_identity(),Some(input));assert!(owner.matches_dock_view(picture));
 let next=owner.dock.render_view(None).stack_body_on_path(bounds,&path).unwrap().2;assert_ne!(published,next);
 let split=owner.committed_dock_identity().unwrap();*owner.dock=dock();assert_ne!(owner.committed_dock_identity(),Some(split));
}
#[test]
fn mutable_loan_invalidates_even_if_user_unwinds() {
 let mut owner=shell_owned::ShellDockState::default();let stamp=owner.committed_dock_identity().unwrap();
 let _=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||{let _=&mut *owner.dock;panic!("after loan");}));
 assert_ne!(owner.committed_dock_identity(),Some(stamp));
}
#[cfg(feature="owner_field_check")]
fn caller_cannot_replace_private_view() { let mut owner=shell_owned::ShellDockState::default();owner.dock_view=todo!(); }
#[cfg(feature="owner_borrow_check")]
fn published_snapshot_cannot_change_while_borrowed() {
 let mut owner=ResolvedDockView::new(dock(),Rect::new(0.0,0.0,0.0,0.0));let (view,_)=owner.snapshot();
 owner.publish(dock(),Rect::new(1.0,2.0,3.0,4.0));let _=view.stack_body_on_path(Rect::new(0.0,0.0,1.0,1.0),&[]);
}

#[test]
fn typed_deref_coercion_preserves_read_and_invalidates_write() {
 fn read(_: &DockState) {} fn write(_: &mut DockState) {}
 let mut owner=shell_owned::ShellDockState::default();let stamp=owner.committed_dock_identity().unwrap();
 read(&owner.dock);assert_eq!(owner.committed_dock_identity(),Some(stamp));
 write(&mut owner.dock);assert_ne!(owner.committed_dock_identity(),Some(stamp));
}
#[test]
fn committed_input_identity_never_wraps_and_owners_are_distinct() {
 let a=shell_owned::ShellDockState::default();let b=shell_owned::ShellDockState::default();assert_ne!(a.committed_dock_identity(),b.committed_dock_identity());
 let mut input=TrackedDock::new(dock());input.identity=Some(CommittedDockIdentity{issuer:1,epoch:u64::MAX});
 let _=&mut *input;assert!(input.identity().is_none());let _=&mut *input;assert!(input.identity().is_none());
}
