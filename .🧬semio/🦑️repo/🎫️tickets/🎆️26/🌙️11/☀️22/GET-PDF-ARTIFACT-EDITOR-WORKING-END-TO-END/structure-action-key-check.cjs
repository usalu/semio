const f=require("node:fs"),p=require("node:path"),a=require("node:assert/strict"),{spawnSync}=require("node:child_process");
const root=__dirname, product=process.argv[2], gen=p.join(root,"🗑️generated"), rows=JSON.parse(f.readFileSync(p.join(root,"structure-action-key-cases.json"),"utf8"));
const source=f.readFileSync(p.join(product,"🔭️view/♿️accessibility/🏷️structure/🦀️.rs"),"utf8");
const native=source.slice(source.indexOf("/// 🔑️ Where"),source.indexOf("/// 🖼️ One figure element"));
const bounded=native.includes("pub fn encode(&self) -> Option<String>");
const lit=JSON.stringify, tests=rows.map(({object,generation,path,depth,first,name})=>{
  const parts=path??Array.from({length:depth},(_,i)=>i===0?first??0:0);
  const reference=[object+"-"+generation,...parts].join("."), fits=Buffer.byteLength(reference)<=512;
  const init=path?"vec!["+path.join(",")+"]":"{let mut path=vec![0;"+depth+"];path[0]="+(first??0)+";path}";
  return "test("+[lit(name),object,generation,init,fits,parts.length<1024?lit(reference):"\"\""].join(",")+");";
});
const rust=[
"#![allow(dead_code)]",
"pub mod semio_ui_contract{pub const UI_TEXT_MAX_BYTES:usize=512;}",
"#[derive(Copy,Clone,Debug,Eq,PartialEq)] struct ObjRef {num:u32,gen:u16}",
native,
"fn test(name:&str,num:u32,generation:u16,path:Vec<usize>,fits:bool,reference:&str){",
"let key=ElementKey{object:ObjRef{num,gen:generation},path};",
...(bounded?[
"let result=key.encode();assert_eq!(result.is_some(),fits,\"{name}\");",
"if let Some(text)=result{assert_eq!(text,reference,\"{name}\");assert_eq!(ElementKey::decode(&text),Some(key),\"{name}\");}",
"if !fits&&!reference.is_empty(){assert!(ElementKey::decode(reference).is_none(),\"{name}\");}",
]:[
"let result=key.encode();assert_eq!(Some(result.len()).is_some(),fits,\"{name}\");assert_eq!(result,reference,\"{name}\");"
]),
"}",
"fn main(){",...tests,"}",
].join("\n");
const src=p.join(gen,"structure-action-key-check.rs"),bin=src.replace(/\.rs$/,process.platform==="win32"?".exe":"-check");
f.writeFileSync(src,rust);
a.equal(spawnSync("rustup",["run","nightly-2026-07-20","rustc","--edition=2021",src,"-o",bin],{stdio:"inherit"}).status,0);
a.equal(spawnSync(bin,[],{stdio:"inherit"}).status,0);
console.log(rows.length,"wire cases matched independent JavaScript length and roundtrip.");
