
#[test]
fn nested_pointer_split_mutation_visits_without_allocating() {
    let target=DockNode::Row(vec![(leaf("left"),0.4),(leaf("draw"),0.6)]);
    let depth=12;
    let mut dock=dock();
    dock.root=(0..depth).fold(target,|child,_|DockNode::Column(vec![(child,1.0)]));
    let path=vec![0;depth];
    let (found,previous)=allocations(||legacy::node_at_mut(&mut dock.root,&path).is_some());
    assert!(found&&previous>=depth-1);
    let (_,current)=allocations(||dock.apply_split_drag_with_origin(&path,0,10.0,100.0,&[0.4,0.6]));
    assert_eq!(current,0);
    let bounds=Rect::new(0.0,0.0,100.0,100.0);
    let mut right=path.clone();
    right.push(1);
    assert_eq!(dock.stack_body_on_path(bounds,&right).unwrap().2,Rect::new(50.0,0.0,50.0,100.0));
    let (missing,refused)=allocations(||candidate::node_at_mut(&mut dock.root,&[usize::MAX]).is_none());
    assert!(missing);
    assert_eq!(refused,0);
    println!("Dock-mutable-path allocations {previous} {current}");
}
