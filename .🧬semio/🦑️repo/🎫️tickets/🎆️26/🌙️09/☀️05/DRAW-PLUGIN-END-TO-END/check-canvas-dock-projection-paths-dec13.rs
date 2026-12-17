
use std::collections::HashMap;

struct Theme;
struct FontAtlas;

fn layout_stack_cap(
    _windows:&[DockStackTab],_labels:&HashMap<String,String>,_icons:&HashMap<String,String>,
    _atlas:&mut FontAtlas,_theme:&Theme,_rect:Rect,_actions:usize,
) {}

fn stack_window_frame(bounds:Rect,_theme:&Theme,_layout:&())->WindowFrame {
    WindowFrame::new(bounds,WindowFrameEdge::new(0.0,Vec::new()),WindowFrameEdge::new(0.0,Vec::new()))
}

#[test]
fn shared_projection_walker_preserves_frame_order_with_fewer_allocations() {
    let source=dock();
    let bounds=Rect::new(-13.0,11.0,240.0,90.0);
    let mut before=Vec::with_capacity(43);
    let mut after=Vec::with_capacity(43);
    let (_,previous)=allocations(||legacy::collect_stack_frames(&source.root,bounds,&[],6.0,&mut before));
    let (_,current)=allocations(||candidate::collect_stack_frames(&source.root,bounds,6.0,&mut after));
    assert_eq!(before,after);
    assert_eq!(after.len(),43);
    assert!(previous>current+50,"previous {previous}, current {current}");
    println!("Dock-projection allocations {previous} {current}");
}

#[test]
fn full_bleed_projection_keeps_empty_drop_bodies() {
    let root=DockNode::Row(vec![(leaf("left"),1.0),(leaf(""),1.0),(leaf("right"),2.0)]);
    let rect=Rect::new(8.0,9.0,120.0,70.0);
    let mut bodies=Vec::new();
    let mut frames=HashMap::new();
    candidate::collect_stack_bodies(&root,rect,&Theme,&HashMap::new(),&mut FontAtlas,0,&mut bodies,&mut frames);
    let mut solver=Vec::new();
    candidate::collect_stack_frames(&root,rect,0.0,&mut solver);
    assert_eq!(bodies,solver);
    assert_eq!(bodies[1],(vec![1],Rect::new(38.0,9.0,30.0,70.0),"".to_owned()));
    assert_eq!(frames.len(),2);
    assert!(!frames.contains_key(""));
}
