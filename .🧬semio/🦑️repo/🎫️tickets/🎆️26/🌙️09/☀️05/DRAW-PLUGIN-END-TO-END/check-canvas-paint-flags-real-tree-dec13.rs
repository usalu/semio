use semio_ui_retained_tree_tree::{Node,NodeFlags,NodeKey,UiTree,WidgetSpec};
use semio_ui_declaration::ui::{UiNode,UiComponentSceneNode,UiPresence,SurfaceKind};
use semio_ui_arena::NodeId;
fn scene(surface_id: &str) -> UiNode {
    UiNode::ComponentScene(UiComponentSceneNode {
        host_id: surface_id.into(),
        surface_id: surface_id.into(),
        controller_id: "ctrl".into(),
        component_kind: SurfaceKind::Canvas2d,
        pane_id: None,
        binding_id: None,
        presence: UiPresence::default(),
        canvas_2d: None,
        world_3d: None,
        node_graph: None,
        text_editor: None,
        table: None,
        paint_2d: None,
        virtual_file_system: None,
        tiled_map: None,
        board2d: None,
        icon_render: None,
        ink_canvas: None,
        graph_timeline: None,
        block_list: None,
        diff_view: None,
        event_feed: None,
        menu: None,
    })
}
struct Window { tree:UiTree }
fn frame_clear(window:&mut Window,node:NodeId){if let Some(flags) = window.tree.node_flags_mut(node) {
                            flags.set(NodeFlags::DIRTY_PAINT, false);
                        }}
fn frame_into_clear(window:&mut Window,node:NodeId){if let Some(flags) = window.tree.node_flags_mut(node) {
                            flags.set(NodeFlags::DIRTY_PAINT, false);
                        }}
struct LayoutDone { root:NodeId }
impl LayoutDone { fn clear(&self,tree:&mut UiTree){if let Some(root) = tree.node_flags_mut(self.root) {
                root.set(NodeFlags::DIRTY_LAYOUT, false);
                root.set(NodeFlags::SUBTREE_DIRTY, false);
                root.set(NodeFlags::DIRTY_PAINT, true);
            }} }
#[test] fn completed_paint_and_root_layout_preserve_scene_source_stamp(){let mut tree=UiTree::new();tree.try_admit_incarnation().unwrap();let node=tree.insert_child(None,Node::new(NodeKey::Positional(0,0),WidgetSpec(scene("x"))));tree.mark_dirty(node,NodeFlags::DIRTY_LAYOUT);let stamp=tree.node_mutation_stamp(node).unwrap();let mut window=Window{tree};frame_clear(&mut window,node);assert_eq!(window.tree.node_mutation_stamp(node),Some(stamp));window.tree.node_flags_mut(node).unwrap().set(NodeFlags::DIRTY_PAINT,true);frame_into_clear(&mut window,node);assert_eq!(window.tree.node_mutation_stamp(node),Some(stamp));LayoutDone{root:node}.clear(&mut window.tree);assert_eq!(window.tree.node_mutation_stamp(node),Some(stamp));let f=window.tree.node(node).unwrap().flags;assert!(!f.contains(NodeFlags::DIRTY_LAYOUT));assert!(!f.contains(NodeFlags::SUBTREE_DIRTY));assert!(f.contains(NodeFlags::DIRTY_PAINT));*window.tree.node_mut(node).unwrap()=Node::new(NodeKey::Positional(0,0),WidgetSpec(scene("y")));assert_ne!(window.tree.node_mutation_stamp(node),Some(stamp));}
