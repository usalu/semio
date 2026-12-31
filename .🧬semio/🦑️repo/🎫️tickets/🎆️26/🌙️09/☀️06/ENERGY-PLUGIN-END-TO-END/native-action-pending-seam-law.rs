#[test]
fn unborn_action_has_no_pending_receiver_action() {
 let leaf = Leaf::<Rename, Operations>{inner:None,staged:None,marker:PhantomData};
 let receiver: &dyn NativeActionReceiving<Operations> = &leaf;
 assert!(!receiver.advance_pending());
 assert!(!receiver.pending_own_action());
 assert!(!receiver.pending_nested_action());
 assert!(receiver.pending_own_request().is_none());
 assert!(receiver.terminal_is_empty());
}
