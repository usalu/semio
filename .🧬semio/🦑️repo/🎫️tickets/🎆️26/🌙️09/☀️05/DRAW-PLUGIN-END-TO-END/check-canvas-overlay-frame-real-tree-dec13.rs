use semio_ui_retained_tree_tree::{AcceptedLayout,Node,NodeKey,UiTree,WidgetSpec};
use semio_ui_declaration::ui::{UiNode,UiPresence,UiTextNode};
use semio_ui_locale::Label;
fn node()->Node {Node::new(NodeKey::Positional(0,0),WidgetSpec(UiNode::Text(UiTextNode{value:Label::data("a"),emphasize:None,data_attributes:None,presence:UiPresence::default(),menu:None})))}
fn rect(x:f32)->AcceptedLayout {AcceptedLayout{x,y:0.0,width:20.0,height:10.0,inline_suffix_width:0.0}}
#[test] fn frame_layout_witness_invalidates_on_acceptance_or_tree_replacement(){let mut first=UiTree::new();assert_eq!(first.layout_publication_witness(),None);first.try_admit_incarnation().unwrap();let id=first.insert_child(None,node());let frame=first.layout_publication_witness().unwrap();assert!(first.write_inactive_layout(id,5,rect(1.0)));assert_eq!(first.layout_publication_witness(),Some(frame));assert!(first.commit_inactive_layout(5));let after=first.layout_publication_witness().unwrap();assert_ne!(after,frame);assert!(first.write_inactive_layout(id,5,rect(2.0)));assert!(first.commit_inactive_layout(5));assert_ne!(first.layout_publication_witness(),Some(after));let mut other=UiTree::new();other.try_admit_incarnation().unwrap();assert_ne!(other.layout_publication_witness().unwrap().0,frame.0);}

struct Frame {overlay_witness:semio_ui_retained_tree_tree::UiOverlayOriginWitness,owner:u64,revision:u64,theme_revision:u64,viewport_revision:u64,viewport_origin:[f32;2],interaction_epoch:u64,layout_witness:(u64,u64)}
struct Window {tree:UiTree,paint_frame:Option<Frame>,revision:u64,theme_revision:u64,viewport_revision:u64,viewport:(f32,f32),presented_interaction_epoch:u64}
struct Viewport{x:f32,y:f32,w:f32,h:f32}
struct Presentation{owner:u64}
fn demand_current(window:&Window,frame:&Frame,owner:u64,viewport:&Viewport)->bool{let fresh = frame.owner == owner && frame.revision == window.revision && frame.theme_revision == window.theme_revision && frame.viewport_revision == window.viewport_revision && window.viewport == (viewport.w, viewport.h) && frame.viewport_origin == [viewport.x, viewport.y] && frame.interaction_epoch == window.presented_interaction_epoch && Some(frame.layout_witness) == window.tree.layout_publication_witness() && Some(frame.overlay_witness) == window.tree.overlay_origin_witness(); fresh}
fn inner_current(window:&Window,owner:u64,offset_x:f32,offset_y:f32)->bool{let fresh = window
            .paint_frame
            .as_ref()
            .is_some_and(|frame| {
                frame.owner == owner
                    && frame.revision == window.revision
                    && frame.theme_revision == window.theme_revision
                    && frame.viewport_revision == window.viewport_revision
                    && frame.viewport_origin == [offset_x, offset_y]
                    && frame.interaction_epoch == window.presented_interaction_epoch
                    && Some(frame.layout_witness) == window.tree.layout_publication_witness()
                    && Some(frame.overlay_witness) == window.tree.overlay_origin_witness()
            }); fresh}
fn basic_current(window:&Window,presentation:Presentation)->bool{let fresh = window
            .paint_frame
            .as_ref()
            .is_some_and(|frame| frame.owner == presentation.owner && frame.revision == window.revision && frame.theme_revision == window.theme_revision && frame.viewport_revision == window.viewport_revision && frame.interaction_epoch == window.presented_interaction_epoch && Some(frame.layout_witness) == window.tree.layout_publication_witness() && Some(frame.overlay_witness) == window.tree.overlay_origin_witness()); fresh}
#[test] fn exact_frame_checks_reject_layout_change_and_viewport_translation(){let mut tree=UiTree::new();tree.try_admit_incarnation().unwrap();let id=tree.insert_child(None,node());let witness=tree.layout_publication_witness().unwrap();let overlay_witness=tree.overlay_origin_witness().unwrap();let frame=Frame{overlay_witness,owner:1,revision:2,theme_revision:3,viewport_revision:4,viewport_origin:[7.0,8.0],interaction_epoch:5,layout_witness:witness};let mut w=Window{tree,paint_frame:Some(frame),revision:2,theme_revision:3,viewport_revision:4,viewport:(200.0,100.0),presented_interaction_epoch:5};let v=Viewport{x:7.0,y:8.0,w:200.0,h:100.0};assert!(demand_current(&w,w.paint_frame.as_ref().unwrap(),1,&v));assert!(inner_current(&w,1,7.0,8.0));assert!(basic_current(&w,Presentation{owner:1}));assert!(!inner_current(&w,1,8.0,8.0));let changed=Viewport{x:8.0,y:8.0,w:200.0,h:100.0};assert!(!demand_current(&w,w.paint_frame.as_ref().unwrap(),1,&changed));assert!(w.tree.write_inactive_layout(id,5,rect(9.0)));assert!(w.tree.commit_inactive_layout(5));assert!(!demand_current(&w,w.paint_frame.as_ref().unwrap(),1,&v));assert!(!inner_current(&w,1,7.0,8.0));assert!(!basic_current(&w,Presentation{owner:1}));}

#[test] fn exact_frame_checks_reject_overlay_origin_changes_and_overflow(){let mut tree=UiTree::new();tree.try_admit_incarnation().unwrap();let id=tree.insert_child(None,node());tree.set_overlay_origins(vec![(id,1.0,2.0)]);let frame=Frame{owner:1,revision:2,theme_revision:3,viewport_revision:4,viewport_origin:[7.0,8.0],interaction_epoch:5,layout_witness:tree.layout_publication_witness().unwrap(),overlay_witness:tree.overlay_origin_witness().unwrap()};let mut w=Window{tree,paint_frame:Some(frame),revision:2,theme_revision:3,viewport_revision:4,viewport:(200.0,100.0),presented_interaction_epoch:5};let v=Viewport{x:7.0,y:8.0,w:200.0,h:100.0};assert!(inner_current(&w,1,7.0,8.0));w.tree.set_overlay_origins(vec![(id,2.0,2.0)]);assert!(!inner_current(&w,1,7.0,8.0));assert!(!basic_current(&w,Presentation{owner:1}));assert!(!demand_current(&w,w.paint_frame.as_ref().unwrap(),1,&v));w.tree.set_overlay_origins(vec![(id,1.0,2.0);9]);assert!(!inner_current(&w,1,7.0,8.0));}
