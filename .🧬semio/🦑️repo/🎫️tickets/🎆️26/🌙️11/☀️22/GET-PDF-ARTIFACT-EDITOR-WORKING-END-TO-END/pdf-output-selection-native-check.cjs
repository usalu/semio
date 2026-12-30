const fs=require("fs"),spawn=require("child_process").spawnSync;
const [argumentsPath,exportPath,actionsPath]=process.argv.slice(2);
const extract=(path,first,last)=>{const s=fs.readFileSync(path,"utf8"),i=s.indexOf(first),j=s.indexOf(last,i+first.length);if(i<0||j<=i)throw Error("missing extraction anchor");return s.slice(i,j);};
const args=extract(argumentsPath,"fn output_argument<","pub fn req_num(");
const request=extract(exportPath,"pub const EXPORT_RESOLUTIONS","/// 🧱️ The most pixels")+
  extract(exportPath,"pub fn export_request(","/// 🗃️ Every image");
const route=extract(actionsPath,'        "export-document" | "print-document" => {\n            let (format, pages, resolution)',"        \"extract-pages\" =>");
if(!route.includes("let (format, pages, resolution) = export_request(snapshot, payload)?;"))throw Error("print is not using the strict decoder");
if(!fs.readFileSync(actionsPath,"utf8").includes("png_resolution(output_resolution_argument(args)?)?"))throw Error("the PNG action is not using the strict resolution");
const stubs=[
  "mod semio_framework_value{ pub enum DslValue{Null,String(String),Number(Number),Object(Vec<(String,DslValue)>),Bool(bool)} pub struct Number(pub f64); impl Number{pub fn as_f64(&self)->f64{self.0}} }",
  "struct Fault; impl Fault{fn with_param(self,_:&str,_:&str)->Self{self}}",
  "enum PdfFault{NumberInvalid}",
  "fn refuse(_:PdfFault,_:impl AsRef<str>)->Fault{Fault}",
  "fn fault(_:impl AsRef<str>)->Fault{Fault}",
  "fn directed_field(_:Option<&semio_framework_value::DslValue>)->String{String::new()}",
  "fn typed_locale(_:Option<&semio_framework_value::DslValue>,_:&str)->Option<()>{None}",
  "fn parse_pdf_number(value:&str,_:Option<()>)->Option<f64>{value.parse().ok()}",
  "struct PdfSnapshot{pages:Vec<()>}",
  "fn parse_page_selection(_: &str,_:usize)->Result<Vec<usize>,Fault>{Ok(vec![0])}",
  "fn resolve_page(_: usize,_:u64)->Result<usize,Fault>{Ok(0)}",
  "enum Value{Null,String(String),Other} impl Value{fn get(&self,_:&str)->Option<&Self>{None} fn as_u64(&self)->Option<u64>{None} fn as_f64(&self)->Option<f64>{None} fn as_str(&self)->Option<&str>{None}}",
  "mod serde_json{pub fn from_str(_: &str)->Result<super::Value,String>{Ok(super::Value::Null)}}",
].join("\n");
const compiled=spawn("rustup",["run","nightly-2026-07-20","rustc","--crate-name","output_selection","--edition=2021","--crate-type=lib","-Awarnings","-Zno-codegen","-"],{input:stubs+"\n"+args+request,stdio:["pipe","inherit","inherit"]});if(compiled.status!==0)process.exit(compiled.status??1);console.log("Pinned Rust accepted both output argument and replay helpers in memory");