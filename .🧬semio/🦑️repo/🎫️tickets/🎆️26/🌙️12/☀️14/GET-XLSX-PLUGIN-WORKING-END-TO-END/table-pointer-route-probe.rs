extern crate self as ui_contract;
extern crate self as semio_ui_wgpu_mounted_layout;
pub const TABLE_COLUMN_WIDTH_PX: f32 = 192.0;
pub const UI_DOCUMENT_NODES: usize = 128;
pub const UI_FIXED_LIST_ITEMS: usize = 32;
#[path = "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🖱️ui/🧬️contract/📊️table-cell-pick/table-band.rs"]
mod table_band;
pub use table_band::TableBandAxis;
use std::collections::BTreeMap;
type NodeId = usize;
#[derive(Clone, Copy, PartialEq)] enum UiState { Idle, Disabled }
struct Presence { state: UiState }
struct Spec(Presence); impl Spec { fn presence(&self) -> &Presence { &self.0 } }
struct Widget(Spec);
#[derive(Clone)] enum DslValue { Object(Vec<(String, DslValue)>), String(String) }
#[derive(Clone, Copy)] enum Trigger { Activate }
struct Address { surface: String, revision: u64, node: u64, node_key: String }
struct Bindings { address: Address, args: DslValue }
struct Action { name: String }
impl Bindings { fn args_for(&self, _: Trigger) -> Option<&DslValue> { Some(&self.args) } fn action_for(&self,_:Trigger)->Option<Action>{Some(Action{name:"interactionSelect".into()})} }
struct Node { parent: Option<NodeId>, spec: Widget, intent: Option<Bindings> }
#[derive(Clone, Copy, PartialEq)] struct UiNodeId(u64);
struct Record { children: Vec<UiNodeId>, key: String }
struct Surface(String); impl Surface { fn as_str(&self) -> &str { &self.0 } }
struct Revision(u64);
struct Document { generation: u64, surface: Surface, revision: Revision, record: Record }
impl Document {
 fn generation(&self) -> u64 { self.generation }
 fn surface(&self) -> &Surface { &self.surface }
 fn revision(&self) -> &Revision { &self.revision }
 fn record(&self, id: UiNodeId) -> Option<&Record> { (id.0 == 0).then_some(&self.record) }
}
struct Window { offset: u32, total: u32 }
struct Table { frozen_rows: Option<u32>, frozen_columns: Option<u32>, interaction_domain: Option<String>, granularity: Option<String>, window: Option<Window>, column_window: Option<Window>, columns: Vec<String> }
struct Row { cell_ids: Vec<String> }
struct Rect { x: f32, y: f32, w: f32, h: f32 }
impl Rect { fn contains(&self, x: f32, y: f32) -> bool { x>=self.x && x<self.x+self.w && y>=self.y && y<self.y+self.h } }
struct UiTree { nodes: Vec<Node>, document: Document, table: Table, rows: Vec<Row> }
impl UiTree {
 fn node(&self, id: NodeId) -> Option<&Node> { self.nodes.get(id) }
 fn document(&self) -> Option<&Document> { Some(&self.document) }
 fn document_id(&self, id: NodeId) -> Option<UiNodeId> { (id < 4).then_some(UiNodeId(id as u64)) }
 fn children(&self, id: NodeId) -> impl Iterator<Item=NodeId> { (1..4).filter(move |_| id == 0) }
 fn absolute_rect(&self, id: NodeId) -> Option<Rect> { (id > 0 && id < 4).then_some(Rect{x:0., y:id as f32 * 24., w:576., h:24.}) }
}
fn document_table(tree:&UiTree,id:NodeId)->Option<&Table>{(id==0).then_some(&tree.table)}
fn document_table_row(tree:&UiTree,id:NodeId)->Option<&Row>{ id.checked_sub(1).and_then(|i|tree.rows.get(i)) }
#[derive(Clone, Copy, Default)] struct EventModifiers { shift:bool, ctrl:bool, meta:bool, alt:bool }
struct Inline; impl Inline { fn is_rtl(&self)->bool {false} }
struct Flow { inline: Inline }
struct Focus { table_anchor:BTreeMap<NodeId,(u32,u32)> }
#[derive(Debug,PartialEq)] struct UiCommand { merge:String, targets:Vec<(String,String)> }
#[derive(Clone,Copy,PartialEq,Eq)] enum CaptureKind { Press }
struct Capture { target: Option<(u64,NodeId,CaptureKind)> }
struct EventRouter { focus:Focus, flow:Flow, capture:Capture }
impl EventRouter {
 fn pointer_row_action(&self,_:&UiTree,_:NodeId,_:f32,_:f32)->Option<usize>{None}
 fn interaction_pick_command(&mut self,_:&UiTree,_:NodeId,merge:&str,targets:&[(String,String)])->Option<UiCommand>{(!targets.is_empty()).then(||UiCommand{merge:merge.into(),targets:targets.to_vec()})}
}
#[path = "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚡️events/table-pointer.rs"] mod table_pointer;
#[path = "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚡️events/table-pointer-route.rs"] mod table_pointer_route;
fn fixture()->(UiTree,EventRouter){
 let table_node=Node{parent:None,spec:Widget(Spec(Presence{state:UiState::Idle})),intent:Some(Bindings{address:Address{surface:"surface".into(),revision:1,node:0,node_key:"grid".into()},args:DslValue::Object(vec![("domainId".into(),DslValue::String("cells".into()))])})};
 let mut nodes=vec![table_node];for _ in 0..3{nodes.push(Node{parent:Some(0),spec:Widget(Spec(Presence{state:UiState::Idle})),intent:None});}
 let rows=(0..3).map(|r|Row{cell_ids:(0..3).map(|c|format!("r{r}c{c}")).collect()}).collect();
 let table=Table{frozen_rows:None,frozen_columns:None,interaction_domain:Some("cells".into()),granularity:Some("cell".into()),window:Some(Window{offset:10,total:13}),column_window:Some(Window{offset:20,total:23}),columns:vec!["A".into(),"B".into(),"C".into()]};
 (UiTree{nodes,document:Document{generation:1,surface:Surface("surface".into()),revision:Revision(1),record:Record{children:vec![UiNodeId(1),UiNodeId(2),UiNodeId(3)],key:"grid".into()}},table,rows},EventRouter{focus:Focus{table_anchor:BTreeMap::new()},flow:Flow{inline:Inline},capture:Capture{target:None}})
}
#[test] fn picks_ranges_and_rejects_bad_origins(){
 let(mut tree,mut router)=fixture();
 let first=router.pointer_table_pick(&tree,2,250.,50.,EventModifiers::default(),None,None).unwrap();assert_eq!(first.command.targets[0].0,"r1c1");
 let toggle=router.pointer_table_pick(&tree,2,250.,50.,EventModifiers{ctrl:true,..Default::default()},None,None).unwrap();assert_eq!(toggle.command.merge,"invertive");
 let range=router.pointer_table_pick(&tree,3,450.,74.,EventModifiers{shift:true,..Default::default()},None,None).unwrap();assert_eq!(range.command.targets.iter().map(|x|x.0.as_str()).collect::<Vec<_>>(),["r1c1","r1c2","r2c1","r2c2"]);
 tree.nodes[0].intent.as_mut().unwrap().address.node=7;assert!(router.pointer_table_pick(&tree,2,250.,50.,EventModifiers::default(),None,None).is_none());
 tree.nodes[0].intent.as_mut().unwrap().address.node=0;tree.table.frozen_rows=Some(1);assert!(router.pointer_table_pick(&tree,2,250.,50.,EventModifiers::default(),None,None).is_none());
 tree.table.frozen_rows=None;tree.document.record.children.swap(0,1);assert!(router.pointer_table_pick(&tree,2,250.,50.,EventModifiers::default(),None,None).is_none());
 tree.document.record.children.swap(0,1);tree.nodes[0].intent.as_mut().unwrap().args=DslValue::Object(vec![("domainId".into(),DslValue::String("wrong".into()))]);assert!(router.pointer_table_pick(&tree,2,250.,50.,EventModifiers::default(),None,None).is_none());
}

#[test] fn drag_binds_capture_revision_generation_and_anchor(){
 let(mut tree,mut router)=fixture();
 let first=router.pointer_table_pick(&tree,1,100.,30.,EventModifiers::default(),None,None).unwrap();
 let drag=table_pointer_route::TablePointerDrag{pointer:1,origin:1,table:first.table,generation:first.generation,revision:first.revision,last:first.coordinate,anchor:first.coordinate,moved:false};
 router.capture.target=Some((1,1,CaptureKind::Press));assert!(router.table_pointer_drag_valid(&tree,drag));
 assert!(router.pointer_table_pick(&tree,1,100.,30.,EventModifiers{shift:true,..Default::default()},Some(drag.table),Some(drag.last)).is_none());
 let next=router.pointer_table_pick(&tree,2,250.,50.,EventModifiers{shift:true,..Default::default()},Some(drag.table),Some(drag.last)).unwrap();
 assert_eq!(next.command.targets.iter().map(|x|x.0.as_str()).collect::<Vec<_>>(),["r0c0","r0c1","r1c0","r1c1"]);
 assert!(router.pointer_table_pick(&tree,2,250.,50.,EventModifiers{shift:true,..Default::default()},Some(99),Some(drag.last)).is_none());
 tree.document.revision.0=2;assert!(!router.table_pointer_drag_valid(&tree,drag));tree.document.revision.0=1;
 tree.document.generation=2;assert!(!router.table_pointer_drag_valid(&tree,drag));tree.document.generation=1;
 tree.nodes[0].intent.as_mut().unwrap().address.node=7;assert!(!router.table_pointer_drag_valid(&tree,drag));tree.nodes[0].intent.as_mut().unwrap().address.node=0;
 tree.nodes[1].parent=Some(2);assert!(!router.table_pointer_drag_valid(&tree,drag));tree.nodes[1].parent=Some(0);
 router.focus.table_anchor.insert(0,(99,99));assert!(!router.table_pointer_drag_valid(&tree,drag));router.focus.table_anchor.insert(0,drag.anchor);
 router.capture.target=None;assert!(!router.table_pointer_drag_valid(&tree,drag));
}
