/** 🧭 Checks the exact sheet DXF progress and publication boundary using fixed neutral stage vectors. */
import assert from "node:assert/strict";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { Database } from "bun:sqlite";
import Parser from "web-tree-sitter";
const ticket=import.meta.dir, generated=join(ticket,"🗑️generated");
const inkDraft=process.argv.includes("--ink-draft");
const geometryDraft=inkDraft||process.argv.includes("--geometry-draft");
const rows=JSON.parse(readFileSync(join(ticket,inkDraft?"bim-dxf-ink-wiring-fragment-1641.json":geometryDraft?"bim-dxf-sheet-command-fragment-1620.json":"bim-dxf-sheet-command-fragment-1624.json"),"utf8"));
const row=rows.at(-1);
const source=readFileSync(join(generated,"sheet-objects",row.after),"utf8");
assert.equal(Bun.SHA256.hash(source,"hex"),row.after);
const vector=JSON.parse(readFileSync(join(ticket,"bim-dxf-sheet-command.json"),"utf8"));
const installed=join(process.cwd(),"node_modules");
await Parser.init({locateFile:()=>join(installed,"web-tree-sitter/tree-sitter.wasm")});
const parser=new Parser();
parser.setLanguage(await Parser.Language.load(join(installed,"tree-sitter-wasms/out/tree-sitter-rust.wasm")));
const tree=parser.parse(source),root=tree.rootNode;
assert.equal(root.hasError(),false);
const items=(kind,name)=>root.descendantsOfType(kind).filter(node=>node.childForFieldName("name")?.text===name).map(node=>node.text);
const item=(kind,name)=>{const [match,...others]=items(kind,name);assert.ok(match && others.length===0,name);return match;};
const sheetsWrite=item("function_item","write");
assert.ok(sheetsWrite.indexOf("return self.write_dxf(snapshot, inferred)")>=0);
assert.ok(sheetsWrite.indexOf("return self.write_dxf(snapshot, inferred)")<sheetsWrite.indexOf("naming::named("));
const declarations=root.descendantsOfType("const_item").filter(node=>/^DXF_/.test(node.childForFieldName("name")?.text??"")).map(node=>node.text);
const previews=new Map();
for(const name of ["REFERENCES","GEOMETRY","WRITE"]){
  const literal=declarations.find(value=>value.startsWith("const DXF_"+name+"_PREVIEW"));
  assert.ok(literal);
  const copy=JSON.parse(literal.match(/r#"(.+)"#/)[1]);
  assert.ok(copy.en?.length && copy.de?.length && copy.en!==copy.de);
  previews.set(name,copy);
}
assert.equal(previews.size,3);
const stub=`
use std::collections::BTreeMap;
#[derive(Default)] struct Project {name:String}
#[derive(Default)] struct Sheet {number:String}
#[derive(Default)] struct ModelSnapshot {project:Project,sheets:BTreeMap<String,Sheet>}
#[derive(Default)] struct ModelInference {sheet_layouts:BTreeMap<String,SheetLayout>}
struct SheetLayout;
struct TitleLabels;
type Fault=String;
fn fault(_: &str,detail:String)->Fault {detail}
fn failed(format:&str,error:impl std::fmt::Display)->Fault {format!("{format}: {error}")}
fn stem(name:&str)->String{name.to_lowercase()}
mod sheets {
    use super::*;
    pub fn file_stem(number:&str)->&str{number}
    pub fn ordered(snapshot:&ModelSnapshot)->Vec<String>{
        let mut rows:Vec<_>=snapshot.sheets.iter().map(|(id,row)|(&row.number,id)).collect();
        rows.sort();
        rows.into_iter().map(|(_,id)|id.clone()).collect()
    }
}
enum Advance {Progress(&'static str),Done(Output)}
struct Output {filename:String,mime_type:&'static str,data:String,encoding:Option<&'static str>,notes:Vec<String>}
#[derive(Default)] struct SheetVectors {turns:u8}
impl SheetVectors {fn advance(&mut self, _: &ModelSnapshot, _: &SheetLayout, budget:usize)->Result<bool,String>{
    assert_eq!(budget,4);self.turns+=1;Ok(self.turns==3)
}}
mod dxf {
    use super::*;
    pub struct SheetDxfGeometry {turns:u8}
    impl SheetDxfGeometry {
        pub fn new(_: &SheetLayout${inkDraft?"":",_: &TitleLabels"})->Self{Self{turns:0}}
        pub fn advance(&mut self,_:&SheetLayout,_:&ModelInference,_:&SheetVectors,${inkDraft?"_:&TitleLabels,":""}budget:usize)->bool{
            assert_eq!(budget,32);self.turns+=1;self.turns==3
        }
        pub fn take_writer(&mut self)->Result<Option<FlatR12Writer>,&'static str>{
            assert_eq!(self.turns,3);Ok(Some(FlatR12Writer{turns:0}))
        }
    }
    pub fn sheet_dxf_writer(_: &ModelInference, _: &str, _: &TitleLabels, _: &SheetVectors)->Result<Option<FlatR12Writer>,&'static str>{Ok(Some(FlatR12Writer{turns:0}))}
    pub struct FlatR12Writer {turns:u8}
    impl FlatR12Writer {
        pub fn advance(&mut self,budget:usize)->Result<bool,&'static str>{assert_eq!(budget,128);self.turns+=1;Ok(self.turns==4)}
        pub fn take_text(&mut self)->Option<String>{(self.turns==4).then(|| "0\\nEOF\\n".into())}
    }
}
#[derive(Default)] struct SheetPages {
    format:String,only:Option<String>,targets:Option<Vec<String>>,labels:Option<TitleLabels>,written:usize,
    dxf_vectors:Option<SheetVectors>,dxf_references_complete:bool,dxf_geometry:Option<dxf::SheetDxfGeometry>,dxf_text:Option<dxf::FlatR12Writer>,
}
`;
const main=`
fn main(){
    let snapshot=ModelSnapshot {project:Project{name:"House".into()},sheets:BTreeMap::from([
        ("sheet-z".into(),Sheet{number:"A-101".into()}),
        ("sheet-a".into(),Sheet{number:"A-101".into()}),
        ("sheet-b".into(),Sheet{number:"Z-200".into()}),
    ])};
    let inferred=ModelInference{sheet_layouts:BTreeMap::from([("sheet-a".into(),SheetLayout)])};
    let mut pages=SheetPages{format:"dxf".into(),labels:Some(TitleLabels),..Default::default()};
    assert_eq!(pages.targets(&snapshot), ["sheet-a"]);
    pages.only=Some("sheet-z".into());
    assert_eq!(pages.targets(&snapshot), ["sheet-z"]);
    pages.only=None;
    pages.targets=Some(pages.targets(&snapshot));
    for _ in 0..15 {
        let stage=pages.work_stage();
        println!("{stage}");
        let advance=pages.write_dxf(&snapshot,&inferred).unwrap();
        if let Advance::Done(out)=advance{
            assert!(out.encoding.is_none() && out.notes.is_empty());
            assert_eq!(pages.written,1);
            println!("{}|{}|{:?}",out.filename,out.mime_type,out.data);
            return
        }
        let Advance::Progress(next)=advance else{unreachable!()};
        assert_eq!(next,pages.work_stage());
        assert_eq!(pages.written,0);
    }
    panic!("Sheet DXF did not finish")
}
`;
const dir=mkdtempSync(join(generated,"sheet-dxf-steps-"));
try {
  const input=join(dir,"main.rs"), binary=join(dir,process.platform==="win32"?"steps.exe":"steps");
  writeFileSync(input,declarations.join("\n")+stub+"impl SheetPages {"+["targets","work_stage","write_dxf"].map(name=>item("function_item",name)).join("\n")+"}"+main);
  const compiled=Bun.spawnSync(["rustc","--edition=2024","-Awarnings",input,"-o",binary]);
  assert.equal(compiled.exitCode,0,compiled.stderr.toString());
  const run=Bun.spawnSync([binary]);
  assert.equal(run.exitCode,0,run.stderr.toString());
  const outputs=run.stdout.toString().trimEnd().split("\n");
  assert.equal(outputs.pop(),[vector.filename,vector.format,JSON.stringify(vector.data)].join("|"));
  const expected=geometryDraft?vector.geometryDraftStages:vector.stages;
  assert.deepEqual(outputs,expected);
  using db=new Database(":memory:");
  const groups=db.query("select value,count(*) n from json_each(?) group by value order by min(key)").all(JSON.stringify(outputs));
  assert.deepEqual(groups,[{value:"bim-sheets-dxf-references",n:3},{value:"bim-sheets-dxf-geometry",n:geometryDraft?3:1},{value:"bim-sheets-dxf-write",n:4}]);
  console.log("DXF command reports each work phase in both languages and publishes only the completed drawing");
} finally {tree.delete();rmSync(dir,{recursive:true,force:true});}
