const fs=require("fs"),{spawnSync}=require("child_process"),base=process.argv[2];const read=name=>fs.readFileSync(base+"/"+name,"utf8");const section=(source,start,end)=>{const a=source.indexOf(start),b=source.indexOf(end,a+start.length);if(a<0||b<0) throw Error(start);return source.slice(a,b)};
const pointerFile="🖐️manipulation/🦀️.rs", drawingFile="🖐️manipulation/✒️drawing/🦀️.rs";
const pointer=section(read(pointerFile),"pub enum PointerMode","/// 🎯️ What a menu request");
const drawing=section(read(drawingFile),"pub fn presentation_step(","/// ⌨️ The crop rectangle");
const stub=`
#![allow(dead_code)]
use std::cell::Cell;
thread_local!{ static SHEETS: Cell<usize> = const { Cell::new(0) }; }
pub struct PdfSnapshot { link:bool }
type Fault=String;
#[derive(Clone, PartialEq, Default)]
pub struct ViewState { placement:String, gesture:String, tools:String, layers:String, editing:String, page:usize }
#[derive(Clone,Copy)] struct PageLayout;
impl PageLayout{ fn of(_: &ViewState)->Self{Self} fn flags(&self)->[bool;2]{[false;2]} }
struct PageSheet;
impl PageSheet{
    fn arranged(_: &PdfSnapshot,_:PageLayout)->Self{SHEETS.with(|count|count.set(count.get()+1));Self}
    fn page_at(&self,_:f64,_:f64)->Option<usize>{Some(0)}
}
#[derive(Default)] struct Pointer{x:f64,y:f64,button:f64,shift:bool,cancelled:bool,toggle:bool}
impl Pointer{ fn parse(payload: &str)->Result<Self,Fault>{Ok(if let Some(button)=payload.strip_prefix("command-"){Self{toggle:true,button:button.parse().unwrap(),..Self::default()}}else{Self::default()})} }
#[derive(Clone,Copy,PartialEq)] enum GestureKind{ Ink, Crop, Move }
struct Gesture{arranged:[bool;2],travelled:bool,kind:GestureKind,handle:usize,points:Vec<[f64;2]>,at:[f64;2],origin:[f64;2]}
impl Gesture{
 fn new(kind:GestureKind,_:&PageSheet,_:&Pointer,_:Vec<()>)->Self{ Self{arranged:[false;2],travelled:true,kind,handle:0,points:vec![],at:[9.;2],origin:[0.;2]} }
 fn decode(text:&str)->Option<Self>{if text.is_empty(){return None};Some(Self{arranged:[text=="changed";2],travelled:true,kind:if text=="crop"{GestureKind::Crop}else{GestureKind::Move},handle:0,points:vec![],at:[9.;2],origin:[0.;2]})}
 fn encode(&self)->String{"moving".into()}
}
#[derive(Default)] pub struct PointerStep{view:Option<ViewState>,effects:Vec<()>, changes:Vec<()>,placement:Option<()>,follow:Option<FollowTarget>}
#[derive(Default)] struct Press{effects:Vec<()>,gesture:Option<Gesture>}
#[derive(Default)] struct Release{effects:Vec<()>,changes:Vec<()>}
const TEXT_TOOL:&str="text";
const INK_MODE:&str="ink";
const CROP_MODE:&str="crop";
const CROP_MINIMUM:f64=4.;
#[derive(Clone, Copy)] struct PendingCrop { page:usize,rect:[f64;4] }
struct ToolSettings { presenting:bool, crop:Option<PendingCrop> }
impl ToolSettings{
 fn decode(text:&str)->Self{Self{presenting:text=="presenting",crop:None}}
 fn encode(&self)->String{"changed".into()}
}
enum ViewIntent{PreviousPage,NextPage}
fn reduce_view(_: &PdfSnapshot,view:&ViewState,_:&ViewIntent,_:(f64,f64),_:&[()])->ViewState{ViewState{page:view.page+1,..view.clone()}}
fn page_clip(_: &PageSheet,_:usize)->Option<[f64;4]>{Some([0.,0.,100.,100.])}
fn clamped(_: [f64;4], point:[f64;2])->[f64;2]{point}
fn ordered(_: [f64;2],_: [f64;2])->[f64;4]{[0.,0.,17.,17.]}
fn ink_call(_: &PageSheet,_:usize,_:&[[f64;2]],_:&ToolSettings)->Option<()>{Some(())}
fn extend(_: &mut Gesture,_:&Pointer,_:[f64;4]){}
fn text_pointer(_: &PdfSnapshot,_:&PageSheet,_:&ViewState,_:&str,_:&Pointer,_:u64)->PointerStep{PointerStep::default()}
fn placement_call(_: &PdfSnapshot,_:&PageSheet,_:&str,_:f64,_:f64)->Option<()>{None}
fn press_layers(_: &PdfSnapshot,_:&PageSheet,_:&[String],_:&Pointer,_:&str)->Press{Press::default()}
fn release_layers(_: &PdfSnapshot,_:&PageSheet,_:Gesture,_:&Pointer,_:&str)->Release{Release::default()}
fn drag(_: &mut Gesture,_:&Pointer){}
fn hit_test_layers(_: &PdfSnapshot,_:&PageSheet,_:f64,_:f64,_:&str)->Option<String>{Some("test".into())}
fn editable_text(_: &PdfSnapshot,_:&PageSheet,hit:&[String],_:&str)->Option<String>{hit.first().cloned()}
fn select_effect(_: &str,_:&str){}
struct FollowTarget;
fn link_annotation(snapshot:&PdfSnapshot,_:&str)->Option<()>{snapshot.link.then_some(())}
fn follow_target(_: &PdfSnapshot,_:&str)->Option<FollowTarget>{Some(FollowTarget)}
`;
const cases=JSON.parse(fs.readFileSync(__dirname+"/pdf-pointer-layout-cases.json","utf8")).map(([name,tool,placement,gesture,changed,presenting,count],i)=>`#[test] fn route_${i}() { let state=ViewState { placement:${JSON.stringify(placement)}.into(), gesture:${JSON.stringify(gesture?(changed?"changed":placement==="crop"?"crop":"active"):"")}.into(), tools:${JSON.stringify(presenting?"presenting":"")}.into(), ..ViewState::default() }; SHEETS.with(|value|value.set(0)); pointer_step(&PdfSnapshot{link:false},&[],&state,PointerMode::Edit,${JSON.stringify(tool)},"{}").unwrap(); assert_eq!(SHEETS.with(Cell::get),${count},${JSON.stringify(name)}); }`);
const linkCases=JSON.parse(fs.readFileSync(__dirname+"/pdf-pointer-link-cases.json","utf8")).map(([name,reading,tool,placement,modifier,button,link,follows,count],i)=>{
    const state=`ViewState { placement:${JSON.stringify(placement==="presenting"?"":placement)}.into(), tools:${JSON.stringify(placement==="presenting"?"presenting":"")}.into(), gesture:${JSON.stringify(tool==="canvasPointerMove"?"active":"")}.into(), ..ViewState::default() }`;
    const payload=JSON.stringify(modifier?`command-${button}`:"{}");
    return `#[test] fn link_${i}() { SHEETS.with(|value|value.set(0)); let step=pointer_step(&PdfSnapshot{link:${link}},&[],&${state},PointerMode::${reading?"Read":"Edit"},${JSON.stringify(tool)},${payload}).unwrap(); assert_eq!(step.follow.is_some(),${follows},${JSON.stringify(name)}); assert_eq!(SHEETS.with(Cell::get),${count},${JSON.stringify(name)}); }`;
});
const edition=["run","nightly-2026-07-20","rustc","--crate-name","fixture","--edition=2021"];
function check(args,input){const result=spawnSync("rustup",[...edition,...args],{input,encoding:"utf8"});if(result.error)throw result.error;if(result.status!==0)throw Error(result.stderr);}
check(["--test","-Zno-codegen","-"],[stub,pointer,`mod drawing { use super::*; ${drawing} } pub use self::drawing::*;`,...cases,...linkCases].join("\n"));
for(const name of [pointerFile,drawingFile,"../🫧️transient/🔭️reader/🦀️.rs","../🫧️transient/🧵️work/🦀️.rs"])check(["-Zparse-crate-root-only=yes",base+"/"+name]);
console.log("Pinned Rust type-checked the extracted pointer, pen, crop and presentation routes and parsed the mounted editor, reader and pointer files.");
