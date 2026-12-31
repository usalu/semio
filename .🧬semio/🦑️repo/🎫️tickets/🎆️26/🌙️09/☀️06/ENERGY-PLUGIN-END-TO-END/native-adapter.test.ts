import {test, expect} from "bun:test";
import {readFileSync} from "node:fs";
import Ajv2020 from "ajv/dist/2020.js";
import {Database} from "bun:sqlite";
import {parseTree,type Node,type ParseError} from "jsonc-parser";
import fixture from "./native-adapter.fixture.json" with {type:"json"};
import schema from "./native-adapter.schema.json" with {type:"json"};

type Route="native"|"epjson"|"refuse-json"|"refuse-utf8"|"fallback";
function strict(node:Node):boolean {
 if(node.type==="number")return Number.isFinite(node.value);
 if(node.type==="object") {const keys=new Set<string>();for(const member of node.children??[]){const [key,value]=member.children??[];if(key?.type!=="string"||keys.has(key.value)||!value||!strict(value))return false;keys.add(key.value);}return true;}
 return (node.children??[]).every(strict);
}
function classify(bytes:Uint8Array):{route:Route,json?:string} {
 if(bytes[0]===0x50&&bytes[1]===0x4b)return {route:"fallback"};
 if((bytes[0]===0xff&&bytes[1]===0xfe)||(bytes[0]===0xfe&&bytes[1]===0xff))return {route:"fallback"};
 let text:string;try{text=new TextDecoder("utf-8",{fatal:true,ignoreBOM:true}).decode(bytes);}catch{return {route:"refuse-utf8"};}
 const dispatch=text.replace(/^\uFEFF+/u,"").replace(/^\p{White_Space}+/u,"");
 if(!dispatch.startsWith("{"))return {route:"fallback"};
 const json=text.startsWith("\uFEFF")?text.slice(1):text;
 const errors:ParseError[]=[];const tree=parseTree(json,errors,{disallowComments:true,allowTrailingComma:false});
 let value:any;try{value=JSON.parse(json)}catch{return {route:"refuse-json"}};
 if(errors.length||!tree||!strict(tree))return {route:"refuse-json"};
 return {route:typeof value?.Building==="object"&&value.Building!==null&&!Array.isArray(value.Building)?"epjson":"native",json};
}
class Model {
 phase="admit";offset=0;work=0;route:Route|undefined;published=false;fallbackSource:Uint8Array|undefined;owners:string[]=[];
 constructor(readonly pages:Uint8Array[],readonly original:Uint8Array){}
 paid(funded:boolean){
  if(!funded||this.phase==="done")return;
  if(this.phase==="admit"){this.owners.push("source");this.phase="copy";}
  else if(this.phase==="copy"){this.offset=Math.min(this.original.length,this.offset+1);if(this.offset===this.original.length){this.owners.push("stable");this.phase="classify";}}
  else if(this.phase==="classify"){this.route=classify(this.original).route;if(this.route==="native"){this.owners.push("receiver");this.phase="receive";}else this.phase="fallback";}
  else if(this.phase==="receive"){this.phase="validate";}
  else if(this.phase==="validate"){this.phase="publish";}
  else if(this.phase==="publish"){this.published=true;this.phase="close";}
  else if(this.phase==="fallback"){this.fallbackSource=this.original;this.phase="close";}
  else if(this.phase==="close"){if(this.owners.length)this.owners.pop();else this.phase="done";}
  this.work++;
 }
 cancel(){if(this.phase!=="done"&&!this.published)this.phase="close";}
 snapshot(){return JSON.stringify([this.phase,this.offset,this.work,this.route,this.published,this.owners]);}
}
test("dispatch, page splits and retained cancellation contract",()=>{
 expect(new Ajv2020({strict:false}).compile(schema)(fixture)).toBe(true);
 const sql=new Database(":memory:");let schedules=0;
 for(const row of fixture.cases){
  const bytes=Uint8Array.from(Buffer.from(row.hex,"hex"));const found=classify(bytes);expect(found.route).toBe(row.route);
  if(found.json){const v=sql.query("select json_valid(?1) as valid, json_type(?1, '$.Building') as building").get(found.json) as {valid:number;building:string|null};expect(v.valid).toBe(1);expect(v.building==="object").toBe(row.route==="epjson");}
  for(let split=0;split<=bytes.length;split++){
   const pages=[bytes.slice(0,split),bytes.slice(split)];const joined=Uint8Array.from(pages.flatMap(p=>[...p]));expect(joined).toEqual(bytes);expect(classify(joined).route).toBe(row.route);
   const m=new Model(pages,joined);const states:string[]=[];while(m.phase!=="done"){const before=m.snapshot();m.paid(false);expect(m.snapshot()).toBe(before);m.paid(true);states.push(m.phase);}if(row.route!=="native")expect(m.fallbackSource).toBe(joined);
   for(let cut=0;cut<states.length;cut++){const x=new Model(pages,joined);for(let n=0;n<cut;n++)x.paid(true);if(x.published||x.phase==="done")continue;x.cancel();while(x.phase!=="done")x.paid(true);expect(x.published).toBe(false);expect(x.owners).toEqual([]);expect(joined).toEqual(bytes);}
   schedules++;
  }
 }
 sql.close();expect(schedules).toBeGreaterThan(100);
});
test("live source preserves the audited dispatch and paid owner boundaries",()=>{
 const a="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/";
 const dispatch=readFileSync(a+"🗂️any/🦀️.rs","utf8"),ep=readFileSync(a+"🧩️deserializers/🗿️artifacts/⚡️epjson/🔖️25.2/✳️any/🦀️.rs","utf8"),json=readFileSync(a+"🧩️deserializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🦀️.rs","utf8"),owner=readFileSync("🧰️framework/🔨️modules/🎒️pack/🔤️json/📥️decode/🧳️receiving/🫴️unique/🦀️.rs","utf8");
 expect(dispatch.indexOf("bytes.starts_with(b\"PK\")")).toBeLessThan(dispatch.indexOf("std::str::from_utf8(bytes)"));
 expect(ep).toContain('root.get("Building")).and_then(Value::as_object).is_some()');
 expect(json).toContain("text.strip_prefix('\\u{feff}').unwrap_or(text)");
 expect(owner).toContain("self.pointer!=input.as_ptr()as usize||self.length!=input.len()");expect(owner).toContain("pub fn terminal_is_empty(&self)");
});
