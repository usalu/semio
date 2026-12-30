const f=require("node:fs"),p=require("node:path"),a=require("node:assert/strict"),{spawnSync}=require("node:child_process"),{DatabaseSync}=require("node:sqlite");
const root=__dirname, product=process.argv[2];const native=f.readFileSync(p.join(product,"🖐️manipulation/🦀️.rs"),"utf8");
const step=native.match(/    if view\.gesture\.is_empty\(\) && matches!\(tool, "canvasPointerMove" \| "canvasPointerUp"\) \{[\s\S]+?\n    \}/)[0];
const cases=JSON.parse(f.readFileSync(p.join(root,"pdf-released-crop-cases.json"),"utf8"));
const db=new DatabaseSync(":memory:");const check=db.prepare("select ?='' and ?='edit' and ?='canvasPointerUp' and ?=1 and ?='crop' and json_extract(?, '$.crop') is not null as clear");
for(const row of cases)a.equal(Boolean(check.get(row.gesture,row.mode,row.action,+row.cancelled,row.tool,JSON.stringify(row.pending?{crop:{page:1,rect:[10,20,30,40]}}:{})).clear),row.cleared,row.name);db.close();
const lit=JSON.stringify, runtime=[
"#![allow(dead_code,unused_variables)] const CROP_MODE:&str=\"crop\";",
"#[derive(Clone,Debug,PartialEq,Eq)] struct ViewState{gesture:String,placement:String,tools:String,page:usize} enum PointerMode{Edit,Read} struct Pointer{cancelled:bool}",
"struct ToolSettings{crop:Option<()>,ink_color:String} impl ToolSettings{fn decode(s:&str)->Self{Self{crop:s.starts_with(\"crop+\").then_some(()),ink_color:\"blue\".into()}} fn encode(&self)->String{self.ink_color.clone()}}",
"#[derive(Default)] struct PointerStep{view:Option<ViewState>}",
"fn pointer_head(view:&ViewState,mode:PointerMode,tool:&str,pointer:&Pointer)->Result<PointerStep,()>{"+step+"\nOk(PointerStep::default())}",
"fn main(){",...cases.map(row=>"let initial=ViewState{gesture:"+lit(row.gesture)+".into(),placement:"+lit(row.tool)+".into(),tools:"+lit(row.pending?"crop+blue":"blue")+".into(),page:7};let next=pointer_head(&initial,PointerMode::"+(row.mode==="edit"?"Edit":"Read")+","+lit(row.action)+",&Pointer{cancelled:"+row.cancelled+"}).unwrap().view;assert_eq!(next,"+(row.cleared?"Some(ViewState{tools:\"blue\".into(),..initial.clone()})":"None")+","+lit(row.name)+");"),"}",
].join("\n");
const src=p.join(root,"🗑️generated","pdf-released-crop-check.rs"),bin=src.replace(/\.rs$/,process.platform==="win32"?".exe":"-check");f.writeFileSync(src,runtime);
a.equal(spawnSync("rustup",["run","nightly-2026-07-20","rustc","--edition=2021",src,"-o",bin],{stdio:"inherit"}).status,0);
a.equal(spawnSync(bin,[],{stdio:"inherit"}).status,0);
console.log(cases.length,"released-crop admission cases agreed with SQLite");
