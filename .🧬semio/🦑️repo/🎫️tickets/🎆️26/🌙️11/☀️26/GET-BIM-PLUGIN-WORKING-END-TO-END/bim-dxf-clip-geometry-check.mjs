/** 🖋️ Runs exact staged geometry, clip cursor and DXF polyline emission in a typed model harness. */
import assert from "node:assert/strict";
import { readFileSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import Parser from "web-tree-sitter";
const here=import.meta.dir, generated=join(here,"🗑️generated"), dependency=join(process.cwd(),"node_modules");
const pinned=name=>{
  const [row]=JSON.parse(readFileSync(join(here,name),"utf8"));
  const value=readFileSync(join(generated,"sheet-objects",row.after),"utf8");
  assert.equal(Bun.SHA256.hash(value,"hex"),row.after);
  return value;
};
const geometry=pinned("bim-dxf-ink-wiring-fragment-1641.json"), clipping=pinned("bim-dxf-clip-cursor-fragment-1633.json");
await Parser.init({locateFile:()=>join(dependency,"web-tree-sitter/tree-sitter.wasm")});
const parser=new Parser();
parser.setLanguage(await Parser.Language.load(join(dependency,"tree-sitter-wasms/out/tree-sitter-rust.wasm")));
const tree=parser.parse(geometry);
assert.equal(tree.rootNode.hasError(),false);
const exact=(kind,name,field="name",key="")=>{
  const fits=tree.rootNode.descendantsOfType(kind).filter(node=>node.childForFieldName(field)?.text===name&&node.text.includes(key));
  assert.equal(fits.length,1,name);
  return fits[0].text;
};
const fixture=JSON.parse(readFileSync(join(here,"bim-dxf-clip-cursor.json"),"utf8"));
const focused=fixture.cases.find(row=>row.id==="closed seam");
const rustNum=n=>Number.isInteger(n)?n+".0":String(n);
const input=points=>points.map(([x,y,b])=>"PlanVertex{x:"+rustNum(x)+",y:"+rustNum(y)+",bulge:"+rustNum(b)+"}").join(",");
const stub=String.raw`
use std::collections::BTreeMap;
#[derive(Clone,Copy,Debug,PartialEq)] struct PlanVertex {x:f64,y:f64,bulge:f64}
struct PlanBounds {min_x:f64,min_y:f64,max_x:f64,max_y:f64}
#[derive(Clone,Copy)] struct PaperRect{x:f64,y:f64,w:f64,h:f64}
impl PaperRect { fn right(&self)->f64{self.x+self.w} fn bottom(&self)->f64{self.y+self.h} }
struct PaperMap;
impl PaperMap {fn point(&self,_:&PaperRect,x:f64,y:f64)->(f64,f64){(x,10.0-y)}}
#[derive(Clone,Copy,PartialEq)] enum PlanStyle {Cut,Projection,Hidden}
struct ElementPen {cut_mm:f64,projection_mm:f64,dash_mm:Vec<f64>}
impl ElementPen {fn tone(&self,_:[f64;3])->Option<[f64;3]>{Some([0.,0.,1.])}}
#[derive(Debug,PartialEq)] enum DxfValue { Str{value:String},Int{value:i64},Double{value:f64} }
struct DxfVertex{ x:f64,y:f64,z:f64,bulge:f64,unknown_group_codes:Vec<(i32,DxfValue)> }
struct DxfPolyline{vertices:Vec<DxfVertex>,closed:bool,layer:String,unknown_group_codes:Vec<(i32,DxfValue)>}
struct Line { layer:String }
struct DxfText { layer:String,position:[f64;3],height:f64,value:String,unknown_group_codes:Vec<(i32,DxfValue)> }
#[derive(Clone,Copy)] enum Anchor {Start,Middle,End}
enum DxfEntity { Line(Line), Polyline(DxfPolyline), Text(DxfText) }
#[derive(Default)] struct DxfSnapshot{header_vars:Vec<DxfHeaderVar>,tables:DxfTables,entities:Vec<DxfEntity>}
#[derive(Default)] struct DxfTables{linetypes:Vec<DxfLinetype>,layers:Vec<DxfLayer>,styles:Vec<DxfStyle>}
struct DxfHeaderVar{name:String,group_code:i32,value:DxfValue,extra_group_codes:Vec<(i32,DxfValue)>}
struct DxfLinetype{name:String,description:String,flags:i16,unknown_group_codes:Vec<(i32,DxfValue)>}
struct DxfLayer{name:String,color:i16,linetype:String,flags:i16,unknown_group_codes:Vec<(i32,DxfValue)>}
struct DxfStyle{name:String,flags:i16,font_name:String,unknown_group_codes:Vec<(i32,DxfValue)>}
const CONTINUOUS:&str="CONTINUOUS";
struct Page { height:f64,entities:Vec<DxfEntity>,layers:Vec<String>,dashes:BTreeMap<Vec<u64>,String> }
impl Page { fn caption(&mut self,_:&PlacedViewport,_:&PlanText){self.entities.push(DxfEntity::Text(DxfText{layer:"text".into(),position:[0.;3],height:1.,value:"text".into(),unknown_group_codes:Vec::new()}));} }
const DASHED:&str="DASHED";
const UNDERLAY_LAYER:&str="sheet-underlay";
struct PlacedViewport {kind:Option<()>,viewport:String,view:String,window:PaperRect,scale:u32,map:PaperMap}
struct SheetLayout {viewports:Vec<PlacedViewport>}
const FRAME_LAYER:&str="sheet-frame";
const SCHEDULE_LAYER:&str="sheet-schedules";
const CAPTION_LAYER:&str="sheet-captions";
const NORTH_LAYER:&str="sheet-north-arrows";
const TITLE_LAYER:&str="sheet-title-block";
const REVISION_LAYER:&str="sheet-revisions";
struct TitleLabels;
struct Mark;
enum SheetInkGroup {Frame,Schedules,Captions,NorthArrows,TitleBlock,Revisions}
enum SheetInkStep {Mark(SheetInkGroup,Mark),Progress,Done}
struct SheetInkCursor {phase:usize}
impl SheetInkCursor {
    fn new()->Self{Self{phase:0}}
    fn step(&mut self,_:&SheetLayout,_:&TitleLabels)->SheetInkStep {
        self.phase+=1;
        match self.phase {
            1=>SheetInkStep::Mark(SheetInkGroup::Frame,Mark),
            2=>SheetInkStep::Progress,
            3=>SheetInkStep::Mark(SheetInkGroup::Schedules,Mark),
            _=>SheetInkStep::Done,
        }
    }
}
impl Page {fn mark(&mut self,layer:&str,_:&Mark){let layer=self.layer(layer);self.entities.push(DxfEntity::Line(Line{layer}));}}

#[derive(Clone,Copy)] struct Fill {r:f64,g:f64,b:f64}
struct Region {outer:Vec<PlanVertex>,holes:Vec<Vec<PlanVertex>>,kind:(),style:PlanStyle,element:String,fill:Option<Fill>}
struct Poly {kind:(),style:PlanStyle,element:String,vertices:Vec<PlanVertex>,closed:bool}
struct PlanText {x:f64,y:f64}
struct Plan {regions:Vec<Region>,polylines:Vec<Poly>,texts:Vec<PlanText>,pens:Vec<ElementPen>}
struct ViewLinework {plan:Plan}
impl ViewLinework {fn printed(&self,_:&str,_:u32)->&Plan {&self.plan}}
struct ModelInference {view_linework:BTreeMap<String,ViewLinework>}
struct VectorStroke{points:Vec<[f64;2]>,closed:bool,colour:Option<[f64;3]>,dashed:bool}
struct SheetVectors {strokes:Vec<VectorStroke>}
impl SheetVectors {fn strokes(&self,_:&str)->&[VectorStroke] {&self.strokes}}
fn window_bounds(_:&PlacedViewport)->PlanBounds{PlanBounds{min_x:0.,min_y:0.,max_x:10.,max_y:10.}}
fn pen_of<'a>(pens:&'a [ElementPen],_:&str)->Option<&'a ElementPen> {pens.first()}
fn kind_class(_:())->&'static str {"path"}
fn snap(value:f64)->f64{(value*1000.).round()/1000.}
`;
const labels=JSON.parse(readFileSync(join(here,"bim-dxf-sheet-labels.json"),"utf8"));
for(const {input,expected} of labels)assert.equal(input.replace(/\p{Cc}+/gu," "),expected);
const rustString=value=>"String::from_utf8(vec!["+Array.from(new TextEncoder().encode(value)).join(",")+"]).unwrap()";
const main=`
fn main() {
 let page=Page{height:10.,entities:vec![],layers:vec![],dashes:BTreeMap::new()};
 let mut g=SheetDxfGeometry {page,snapshot:None,ink:SheetInkCursor::new(),path:PathOutput{cursor:clip::ClipCursor::default(),current:Vec::new()},phase:GeometryPhase::Frame,viewport:0,part:0,item:0,ring:0};
 let layout=SheetLayout{viewports:vec![PlacedViewport{kind:Some(()),viewport:"vp".into(),view:"v".into(),window:PaperRect{x:0.,y:0.,w:10.,h:10.},scale:100,map:PaperMap}]};
 let long:Vec<_>=(0..100_000).map(|i|PlanVertex{x:f64::from(i%9)+0.25,y:2.,bulge:0.}).collect();
 let outer=vec![${input(focused.vertices)}];
 let inferred=ModelInference{view_linework:BTreeMap::from([("v".into(),ViewLinework{plan:Plan{regions:vec![Region{outer,holes:vec![],kind:(),style:PlanStyle::Cut,element:"e".into(),fill:Some(Fill{r:1.,g:0.,b:0.})}],polylines:vec![Poly{kind:(),style:PlanStyle::Projection,element:"e".into(),vertices:long,closed:false}],texts:vec![PlanText{x:-1.,y:0.},PlanText{x:1.,y:0.}],pens:vec![ElementPen{cut_mm:0.4,projection_mm:0.2,dash_mm:vec![2.0,-1.0]}]}})])};
 let references=SheetVectors{strokes:vec![VectorStroke{points:vec![[-2.,4.],[12.,4.]],closed:false,colour:Some([0.,1.,0.]),dashed:true}]};
 assert!(!g.advance(&layout,&inferred,&references,&TitleLabels,0));
 assert!(g.page.entities.is_empty());
 let mut count=0;
 let mut max_entities_in_turn=0;
 let mut previous=0;
 while !g.advance(&layout,&inferred,&references,&TitleLabels,1) {
     count+=1;
     assert!(count<200_100);
     let entities=g.page.entities.len();
     max_entities_in_turn=max_entities_in_turn.max(entities-previous);
     previous=entities;
 }
 assert!(count>200_000);
 assert!(max_entities_in_turn<=1);
 let snapshot=g.snapshot.expect("finished sheet");
 assert!(g.page.entities.is_empty() && g.page.dashes.is_empty());
 assert_eq!(snapshot.tables.layers.iter().map(|layer|layer.name.as_str()).collect::<Vec<_>>(),["sheet-frame","sheet-underlay","path","sheet-schedules"]);
 assert_eq!(snapshot.tables.linetypes.iter().map(|line|line.name.as_str()).collect::<Vec<_>>(),["CONTINUOUS","DASHED","DASH_1"]);
 let [DxfEntity::Line(frame),DxfEntity::Polyline(under),DxfEntity::Polyline(region),DxfEntity::Polyline(path),DxfEntity::Text(text),DxfEntity::Line(schedule)] = snapshot.entities.as_slice() else { panic!("drawing order changed") };
 assert_eq!(frame.layer,"sheet-frame");
 assert_eq!(schedule.layer,"sheet-schedules");
 assert_eq!(under.layer,"sheet-underlay");
 assert_eq!(under.unknown_group_codes,[(6,DxfValue::Str{value:"DASHED".into()}),(62,int(3))]);
 assert_eq!(under.vertices.iter().map(|v|[v.x,v.y]).collect::<Vec<_>>(),[[0.,6.],[10.,6.]]);
 assert_eq!(region.layer,"path");
 assert!(!region.closed);
 assert_eq!(region.vertices.iter().map(|v|PlanVertex{x:v.x,y:v.y,bulge:v.bulge}).collect::<Vec<_>>(), [${input(focused.rings[0])}]);
 assert_eq!(region.unknown_group_codes,[(40,real(0.4)),(41,real(0.4)),(6,DxfValue::Str{value:"DASH_1".into()}),(62,int(1))]);
 assert_eq!(path.vertices.len(),100_000);
 assert_eq!(path.unknown_group_codes,[(40,real(0.2)),(41,real(0.2)),(6,DxfValue::Str{value:"DASH_1".into()}),(62,int(5))]);
 assert_eq!(text.layer,"text");
 let mut labels=Page{height:10.,entities:vec![],layers:vec![],dashes:BTreeMap::new()};
 ${labels.map(({input,expected})=>`labels.text("label",[0.;3],1.,Anchor::Start,false,0.,&${rustString(input)}); let Some(DxfEntity::Text(text))=labels.entities.last() else {panic!("missing label")}; assert_eq!(text.value,${rustString(expected)});`).join("\n")}
 println!("Exact sheet geometry emitted the expected cropped coordinates, schedule/view order, and styled paths while yielding inside a 100,000-vertex polyline");
}
`;
const clean=source=>source.replaceAll(", semio_framework_value::RetireOwned","").replaceAll("#[derive(semio_framework_value::RetireOwned)]","");
const clip=clean(clipping.split("\n").filter(line=>!line.startsWith("//!")).join("\n")).replace(/use semio_s_artifact_bim_model_plan_linework[^;]+;/u,"use super::{PlanBounds, PlanVertex};");
const pageMethods=["layer","point","push_path","weigh","advance_tables","text"].map(name=>exact("function_item",name)).join("\n");
const helpers=["register_dash","aci","real","int","snapshot_header","dash_linetype","dxf_layer","single_line_text","ink_layer","header","linetype"].map(name=>exact("function_item",name)).join("\n");
const pathCode=["PathPaint","PathOutput"].map(name=>exact("struct_item",name)).join("\n")
  +exact("impl_item","PathPaint<'_>","type")+exact("impl_item","PathOutput","type");
const geometryCode="#[derive(Clone, Copy, PartialEq, Eq)]\n"+exact("enum_item","GeometryPhase")+exact("struct_item","SheetDxfGeometry")+"\nimpl SheetDxfGeometry {"+exact("function_item","advance","name","layout: &SheetLayout")+"}";
const scratch=mkdtempSync(join(generated,"sheet-clip-"));
try {
  const input=join(scratch,"main.rs"), executable=join(scratch,process.platform==="win32"?"check.exe":"check");
  writeFileSync(input,stub+"mod clip{"+clip+"}\nimpl Page{"+pageMethods+"}\n"+helpers+clean(pathCode+geometryCode)+main);
  const compiled=Bun.spawnSync(["rustc","--edition=2024","-Awarnings",input,"-o",executable]);
  assert.equal(compiled.exitCode,0,compiled.stderr.toString());
  const run=Bun.spawnSync([executable]);assert.equal(run.exitCode,0,run.stderr.toString());
  console.log(run.stdout.toString().trim());
} finally {tree.delete();rmSync(scratch,{recursive:true,force:true});}
