const f=require("node:fs"),p=require("node:path"),a=require("node:assert/strict"),{spawnSync}=require("node:child_process"),{DatabaseSync}=require("node:sqlite");
const root=__dirname, panel=f.readFileSync(p.join(process.argv[2],"🗂️panels/🦀️.rs"),"utf8");
const arm=panel.match(/            let (?:marker|active) = [^\n]+\n(?:            let marker = [^\n]+\n)?            (?:item|item_with_selection)\([^\n]+/)[0];
const rows=JSON.parse(f.readFileSync(p.join(root,"compare-selected-cases.json")));
const db=new DatabaseSync(":memory:");const oracle=db.prepare("select coalesce(? = ?, 0) as selected");
for(const row of rows)a.equal(Boolean(oracle.get(row.active,row.index).selected),row.selected,row.name);db.close();
const selectedBuilder=f.readFileSync("🧰️framework/🔨️modules/🖱️ui/🧬️contract/🏗️builder/🌲️tree-builders/🦀️.rs","utf8").match(/    pub fn selected\(mut self, selected: bool\) -> Self \{[\s\S]+?\n    \}/)[0];
const helper=panel.match(/fn item_with_selection\([\s\S]+?\n\}/)?.[0];
const item=panel.match(/fn item\([\s\S]+?\n\}/)[0];
const runtime=[
"#![allow(dead_code)]",
"type UiAssemblyResult<T> = Result<T, ()>; type UiValue=();",
"mod ui {pub struct Label(pub super::UiText);} struct UiText; impl UiText {fn clipped(_: &str)->Self{Self}}",
"mod semio_ui_contract { use super::{ui,UiAssemblyResult}; pub struct BuiltNode(pub Option<bool>); pub struct Builder{selected:Option<bool>}",
"pub fn tree_item(_:ui::Label)->Builder{Builder{selected:None}}",
"impl Builder{fn unused(){} "+selectedBuilder+" pub fn try_id(self,_:&str)->UiAssemblyResult<Self>{Ok(self)} pub fn target(self,_:())->Self{self} pub fn try_build(self)->UiAssemblyResult<BuiltNode>{Ok(BuiltNode(self.selected))}}}",
"mod semio_plugin { pub fn activation_target(_: ((),Option<()>))->Result<(),()>{Ok(())} }",
"fn inspector_action(_: &str,_:&str)->UiAssemblyResult<()> { Ok(()) } fn error(_: &str) {}",
"fn arguments(_: &[(&str,&str)],_: &[(&str,f64)])->UiAssemblyResult<UiValue>{Ok(())}",
"struct Report{active:Option<usize>} impl Report{fn action_token(&self)->Option<&str>{Some(\"lookup-token\")}}",
item,helper??"",
"fn row(report:&Report,index:usize)->UiAssemblyResult<semio_ui_contract::BuiltNode>{let (kind,page,excerpt,controller_id)=(\"change\",\"page\",\"excerpt\",\"controller\");"+arm+"}",
"fn main(){",...rows.map(row=>"assert_eq!(self::row(&Report{active:"+(row.active===null?"None":"Some("+row.active+")")+"},"+row.index+").unwrap().0.unwrap_or(false),"+row.selected+","+JSON.stringify(row.name)+");"),"}"].join("\n");
const src=p.join(root,"🗑️generated","compare-selected-check.rs"),bin=src.replace(/\.rs$/,process.platform==="win32"?".exe":"-check");f.writeFileSync(src,runtime);
a.equal(spawnSync("rustup",["run","nightly-2026-07-20","rustc","--edition=2021",src,"-o",bin],{stdio:"inherit"}).status,0);
a.equal(spawnSync(bin,[],{stdio:"inherit"}).status,0);
console.log(rows.length,"actual Compare row and selected builder cases matched SQLite");
