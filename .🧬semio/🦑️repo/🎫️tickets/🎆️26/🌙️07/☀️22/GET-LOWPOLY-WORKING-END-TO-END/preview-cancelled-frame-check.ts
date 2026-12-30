import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { Database } from "bun:sqlite";

const root=join(process.cwd(),"🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖍️draw/🎮️execution/🧷️prepared-upload-and-present-steps");
const source=readFileSync(join(root,"🦀️.rs"),"utf8");
const fixture=readFileSync(join(root,"🧪️tests/preview-cancelled-frame.csv"),"utf8").trim().split("\n").map(row=>row.split(","));
const helper=source.split("\n").find(line=>line.startsWith("fn preview_frame_cancelled("));
if(!helper) throw new Error("missing cancellation helper");
const start=source.indexOf("if self.accepted_previews.iter().flatten().any(|owner|preview_frame_cancelled");
if(start<0) throw new Error("missing pre-presentation guard");
let open=source.indexOf("{",start),end=open+1,depth=1;
while(depth){if(source[end]==="{")depth++;else if(source[end]==="}")depth--;end++;}
const guard=source.slice(start,end);
const db=new Database(":memory:");
const oracle=db.query("select (? is not null and ? = ? and ? = 1) as rejected");
for(const [name,drawn,witness,cancelled,expected] of fixture){const d=drawn==="none"?null:drawn;const w=witness==="none"?null:witness;const result=oracle.get(w,d,w,Number(cancelled)) as {rejected:number};if(Boolean(result.rejected)!==Boolean(Number(expected)))throw new Error(name);}
db.close();
const tests=fixture.map(([name,drawn,witness,cancelled,expected],i)=>`#[test] fn case_${i}(){let mut gpu=Gpu{accepted_previews:vec![Some(Owner{drawn:${drawn==="none"?"None":`Some(${drawn==="current"?1:2})`},handle:Some(Handle{cancelled:${cancelled==="1"}})})],published:1};let mut cursor=Cursor{witness:${witness==="none"?"None":"Some(1)"},cancelled_preview:false};let done=gpu.present(&mut cursor).unwrap();assert_eq!(cursor.cancelled_preview,${expected==="1"},${JSON.stringify(name)});assert_eq!(done,${expected!=="1"});assert_eq!(gpu.published,${expected==="1"?1:2});}`).join("\n");
const harness=`type RasterTextureWitness=u64;
${helper}
struct Handle{cancelled:bool} impl Handle{fn is_cancelled(&self)->bool{self.cancelled}}
struct Owner{drawn:Option<u64>,handle:Option<Handle>}
struct Cursor{witness:Option<u64>,cancelled_preview:bool}
struct Gpu{accepted_previews:Vec<Option<Owner>>,published:u8}
impl Gpu{fn present(&mut self,cursor:&mut Cursor)->Result<bool,()>{${guard} self.published+=1;Ok(true)}}
${tests}`;
const out=join(dirname(import.meta.path),"🗑️generated");mkdirSync(out,{recursive:true});writeFileSync(join(out,"preview-cancelled-frame.rs"),harness);
console.log(`SQLite checked ${fixture.length} cases; extracted actual pre-presentation guard`);
