use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

thread_local! { static COUNT:Cell<Option<usize>>=const{Cell::new(None)}; }

struct Meter;
#[global_allocator]
static ALLOCATOR:Meter=Meter;
unsafe impl GlobalAlloc for Meter {
    unsafe fn alloc(&self,layout:Layout)->*mut u8 {
        COUNT.with(|count| { if let Some(value)=count.get(){count.set(Some(value+1));} });
        unsafe {System.alloc(layout)}
    }
    unsafe fn dealloc(&self,pointer:*mut u8,layout:Layout) { unsafe {System.dealloc(pointer,layout)} }
}

fn allocations<T>(work:impl FnOnce()->T)->(T,usize) {
    COUNT.with(|count|count.set(Some(0)));
    let output=work();
    (output,COUNT.with(|count|count.replace(None).unwrap()))
}

fn leaf(id:&str)->DockNode { DockNode::Stack{windows:Vec::new(),active:id.to_owned()} }

fn dock()->DockState {
    DockState{root:DockNode::Row(vec![
        (DockNode::Column((0..40).map(|_|(leaf("unrelated"),1.0)).collect()),1.0),
        (DockNode::Column(vec![(leaf("top"),1.0),(leaf("draw"),2.0)]),3.0),
        (leaf("spare"),2.0),
    ]),active_window_id:Some("draw".into()),maximized_stack:None,active_stack:None,
        split_resize_origin:vec![],mobile:false,coarse_pointer:false}
}

#[test]
fn direct_path_matches_existing_axis_arithmetic_without_allocating() {
    let dock=dock();
    let bounds=Rect::new(-13.0,11.0,240.0,90.0);
    for path in [&[][..],&[0,18],&[1],&[1,0],&[1,1],&[2],&[3],&[2,0],&[1,usize::MAX]] {
        let (legacy,previous)=allocations(||legacy::solve_node_bounds(&dock.root,bounds,path,&[],6.0));
        let (current,cost)=allocations(||candidate::solve_dock_path(&dock.root,bounds,path,6.0));
        assert_eq!(current.map(|(_,rect)|rect),legacy,"path {path:?}");
        assert_eq!(cost,0);
        if path==[1,1] {
            assert!(previous>40);
            let (_,rect)=current.unwrap();
            println!("Dock-geometry split {} {} {} {}",rect.x,rect.y,rect.w,rect.h);
        }
    }
    let path=vec![1];
    let (extent,cost)=allocations(||dock.split_axis_extent(&path,bounds,6.0));
    assert_eq!(extent,Some(84.0));
    assert_eq!(cost,0);
}

#[test]
fn live_split_move_changes_the_body_without_another_plan() {
    let mut dock=dock();
    let bounds=Rect::new(-13.0,11.0,240.0,90.0);
    let path=[1,1];
    let (_,active,old)=dock.stack_body_on_path(bounds,&path).unwrap();
    assert_eq!(active,"draw");
    println!("Dock-geometry bleed {} {} {} {}",old.x,old.y,old.w,old.h);
    let moved=dock.stack_body_on_path(Rect::new(bounds.x+7.0,bounds.y,bounds.w,bounds.h),&path).unwrap().2;
    assert_eq!(moved,Rect::new(old.x+7.0,old.y,old.w,old.h));
    dock.apply_split_drag_with_origin(&Vec::new(),0,20.0,240.0,&[1.0,3.0,2.0]);
    let (_,active,new)=dock.stack_body_on_path(bounds,&path).unwrap();
    assert_eq!(active,"draw");
    assert_ne!(old,new);
    assert_eq!(new,Rect::new(old.x+20.0,old.y,old.w-20.0,old.h));
    assert!(dock.stack_body_on_path(bounds,&[1]).is_none());
}

#[test]
fn maximized_body_shares_window_frame_clamp() {
    let mut dock=dock();
    dock.maximized_stack=Some(vec![1,1]);
    let bounds=Rect::new(8.0,9.0,-12.0,25.0);
    let (_,active,body)=dock.stack_body_on_path(bounds,&[1,1]).unwrap();
    assert_eq!(active,"draw");
    assert_eq!(body,WindowFrame::new(bounds,WindowFrameEdge::new(0.0,Vec::new()),WindowFrameEdge::new(0.0,Vec::new())).content_clip_rect());
    assert_eq!(body,Rect::new(8.0,9.0,0.0,25.0));
    assert!(dock.stack_body_on_path(bounds,&[2]).is_none());
}

#[test]
fn zero_and_nonfinite_weights_preserve_legacy_fallback() {
    let root=DockNode::Row(vec![(leaf("a"),0.0),(leaf("b"),f32::NAN),(leaf("c"),-5.0)]);
    let rect=Rect::new(-20.0,4.0,52.0,8.0);
    for i in 0..3 {
        let path=[i];
        let legacy=legacy::solve_node_bounds(&root,rect,&path,&[],200.0);
        assert_eq!(candidate::solve_dock_path(&root,rect,&path,200.0).map(|(_,bounds)|bounds),legacy);
    }
}
