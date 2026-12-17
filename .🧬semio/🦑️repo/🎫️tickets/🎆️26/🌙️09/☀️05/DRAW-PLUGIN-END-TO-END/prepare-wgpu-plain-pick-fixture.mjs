import {readFileSync,writeFileSync} from 'node:fs';
import {join} from 'node:path';
const stage='.cache/wgpu-tree-hot',meta=JSON.parse(readFileSync(join(stage,'stage.json'),'utf8')),p=Object.keys(meta.bases)[0],text=readFileSync(join(stage,'tree',p),'utf8');
function section(start,end){let a=text.indexOf(start),b=text.indexOf(end,a+start.length);if(a<0||b<0)throw Error('missing exact staged fragment '+start);return text.slice(a,b)}
const old=section('pub(super) fn tree_ordered_items(', 'fn tree_first_pick_v1'),candidate=section('fn tree_first_pick_v1', 'pub(super) fn tree_spec(');
const pre=`#[derive(Clone,Debug)] struct Label(String); impl Label {fn as_str(&self)->&str{&self.0}}
#[derive(Clone,Debug)] struct Presence{selected:bool}
#[derive(Clone,Debug)] struct UiTreeItemNode{id:String,label:Label,granularity:Option<String>,presence:Presence,items:Option<Vec<UiTreeItemNode>>}
#[derive(Clone,Debug)] struct Section{items:Vec<UiTreeItemNode>}
mod semio_ui_declaration {pub mod ui {pub use crate::Tree as UiTreeNode;}}
#[derive(Clone,Debug)] pub struct Tree{sections:Vec<Section>}
#[derive(Clone,Debug)] struct TreeNavRow{id:String,level:usize,expanded:Option<bool>,label:String}
const TREE_NAV_DEPTH_CAP:usize=64;const TREE_NAV_ROW_CAP:usize=4096;
`;
const tests=`
fn item(id:&str,g:Option<&str>)->UiTreeItemNode{UiTreeItemNode{id:id.into(),label:Label(id.into()),granularity:g.map(str::to_owned),presence:Presence{selected:false},items:None}}
fn old_pick(tree:&Tree,id:&str)->Option<(String,String)>{tree_ordered_items(tree).iter().find(|(row,_,_)|row.id==id).and_then(|(row,g,_)|g.clone().map(|g|(row.id.clone(),g)))}
fn new_pick(tree:&Tree,id:&str)->Option<(String,String)>{tree_first_pick_v1(tree,id).and_then(|item|item.granularity.clone().map(|g|(item.id.clone(),g)))}
#[test] fn exact_equivalence_and_boundaries(){let mut rows=(0..4100).map(|i|item(&format!("row{i}"),Some("node"))).collect::<Vec<_>>();rows[3]=item("duplicate",None);rows[9]=item("duplicate",Some("other"));let mut nested=item("parent",Some("p"));nested.items=Some(vec![item("child",Some("child-g"))]);rows[12]=nested;let tree=Tree{sections:vec![Section{items:rows}]};for id in ["row0","duplicate","parent","child","row4094","row4095","row4096","missing"]{assert_eq!(new_pick(&tree,id),old_pick(&tree,id),"{id}");}assert_eq!(new_pick(&tree,"duplicate"),None);assert_eq!(new_pick(&tree,"child"),Some(("child".into(),"child-g".into())));}
#[test] fn depth_cap_matches(){let mut x=item("deep",Some("g"));for i in 0..65{let mut p=item(&format!("p{i}"),None);p.items=Some(vec![x]);x=p;}let t=Tree{sections:vec![Section{items:vec![x]}]};assert_eq!(new_pick(&t,"deep"),old_pick(&t,"deep"));}
`;
writeFileSync(process.argv[2],pre+old.replace('pub(super) fn tree_ordered_items','fn tree_ordered_items')+candidate+tests);
