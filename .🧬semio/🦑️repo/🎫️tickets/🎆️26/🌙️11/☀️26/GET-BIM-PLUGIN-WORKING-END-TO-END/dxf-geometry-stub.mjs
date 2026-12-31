import fs from 'node:fs';
import path from 'node:path';
import assert from 'node:assert/strict';
import Parser from 'web-tree-sitter';

const root = path.join(import.meta.dirname, '🗑️generated');
const id = '42689bdd6aaaa2c0302aa58ab18e7bbe71812c35e9a9b18ae2db2eae84ee338c';
const source = fs.readFileSync(path.join(root, 'sheet-objects', id), 'utf8');
assert.equal(Bun.SHA256.hash(source, 'hex'), id);
await Parser.init({ locateFile: () => path.join(process.cwd(), 'node_modules/web-tree-sitter/tree-sitter.wasm') });
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(path.join(process.cwd(), 'node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm')));
const tree = parser.parse(source);
const methods = tree.rootNode.descendantsOfType('function_item').filter(node => node.childForFieldName('name')?.text === 'advance');
assert.equal(methods.length, 1);
const stub = String.raw`
use std::collections::BTreeMap;
struct Line { layer:String, unknown_group_codes:Vec<(i32,i32)> }
struct Text { layer:String }
enum DxfEntity { Line(Line), Polyline(Line), Text(Text) }
struct Page { entities:Vec<DxfEntity>, layers:Vec<String> }
impl Page {
 fn layer(&mut self, s:&str) {if !self.layers.iter().any(|x|x==s) {self.layers.push(s.into())}}
 fn underlay(&mut self,_:&(),_:&()) {self.entities.push(DxfEntity::Line(Line{layer:"underlay".into(),unknown_group_codes:vec![]}))}
 fn stroke(&mut self,_:&Placed,_:&(),_:(),_:(),_:Option<&()>,_:&Vec<()>,_:bool) {self.entities.push(DxfEntity::Polyline(Line{layer:"path".into(),unknown_group_codes:vec![]}))}
 fn caption(&mut self,_:&Placed,_:&PlanText) {self.entities.push(DxfEntity::Text(Text{layer:"text".into()}))}
}
struct Placed {kind:Option<()>,viewport:String,view:String,window:(),scale:u32}
struct SheetLayout {viewports:Vec<Placed>}
#[derive(Clone,Copy)] struct Fill {r:f64,g:f64,b:f64}
struct Region {outer:Vec<()>,holes:Vec<Vec<()>>,kind:(),style:(),element:String,fill:Option<Fill>}
struct Poly {kind:(),style:(),element:String,vertices:Vec<()>,closed:bool}
struct PlanText {x:f64,y:f64}
struct Plan {regions:Vec<Region>,polylines:Vec<Poly>,texts:Vec<PlanText>,pens:()}
struct ViewLinework {plan:Plan}
impl ViewLinework {fn printed(&self,_:&str,_:u32)->&Plan {&self.plan}}
struct ModelInference {view_linework:BTreeMap<String,ViewLinework>}
struct SheetVectors {strokes:Vec<()>}
impl SheetVectors {fn strokes(&self,_:&str)->&[()] {&self.strokes}}
fn window_bounds(_:&Placed) {}
fn pen_of<'a>(_:&'a (),_:&str)->Option<&'a ()> {None}
fn int(v:i64)->i32 {v as i32}
fn aci(_:[f64;3])->i64 {7}
mod clip {pub fn inside(_: &(),x:f64,_:f64)->bool {x>=0.0}}
struct SheetDxfGeometry {page:Option<Page>,marks:Vec<Vec<DxfEntity>>,phase:usize,viewport:usize,part:usize,item:usize,ring:usize,ready:bool}
`;
const main = String.raw`
fn main() {
 let line=|s:&str| DxfEntity::Line(Line{layer:s.into(),unknown_group_codes:vec![]});
 let mut g=SheetDxfGeometry {page:Some(Page{entities:vec![],layers:vec![]}),marks:vec![vec![line("frame")],vec![line("schedules")],vec![line("captions")],vec![line("arrows")],vec![line("title")],vec![line("revisions")]],phase:0,viewport:0,part:0,item:0,ring:0,ready:false};
 let layout=SheetLayout{viewports:vec![Placed{kind:Some(()),viewport:"vp".into(),view:"v".into(),window:(),scale:100}]};
 let inferred=ModelInference{view_linework:BTreeMap::from([("v".into(),ViewLinework{plan:Plan{regions:vec![Region{outer:vec![],holes:vec![vec![]],kind:(),style:(),element:"e".into(),fill:Some(Fill{r:1.,g:0.,b:0.})}],polylines:vec![Poly{kind:(),style:(),element:"e".into(),vertices:vec![],closed:false}],texts:vec![PlanText{x:-1.,y:0.},PlanText{x:1.,y:0.}],pens:()}})])};
 let references=SheetVectors{strokes:vec![()]};
 assert!(!g.advance(&layout,&inferred,&references,0));
 let mut count=0;
 while !g.advance(&layout,&inferred,&references,1) {count+=1;assert!(count<100)}
 assert!(count>10);
 let page=g.page.unwrap();
 let layers:Vec<&str>=page.entities.iter().map(|e|match e {DxfEntity::Line(v)|DxfEntity::Polyline(v)=>v.layer.as_str(),DxfEntity::Text(v)=>v.layer.as_str()}).collect();
 assert_eq!(layers,["frame","underlay","path","path","path","text","schedules","captions","arrows","title","revisions"]);
 for e in &page.entities[2..4] {if let DxfEntity::Polyline(v)=e {assert_eq!(v.unknown_group_codes,[(62,7)])} else {panic!("region")}}
 println!("Exact geometry advance honors zero and single-step budgets and canonical stage order in typed stubs.");
}
`;
fs.writeFileSync(path.join(root, 'dxf-geometry-stub.rs'), stub + '\nimpl SheetDxfGeometry {\n' + methods[0].text + '\n}\n' + main);
tree.delete();
console.log('Prepared exact advance method and typed stub test.');
