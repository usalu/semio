import { createHash } from "node:crypto";
import { readFileSync, existsSync } from "node:fs";
import { resolve, relative } from "node:path";

const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/📐️geometry/🧵️prepare"),main=resolve(root,"🦀️.rs"),emitter=resolve(root,"🔄️revolve/🦀️.rs"),axis=resolve(root,"🔄️revolve/axis.rs"),tests=resolve(root,"🔄️revolve/🧪️tests/🦀️.rs");
const hash=(value:string)=>createHash("sha256").update(value).digest("hex"),one=(text:string,old:string,next:string)=>{if(text.split(old).length!==2)throw Error("wiring anchor changed");return text.replace(old,next);};
const original=readFileSync(main,"utf8"),current=hash(original);
if(current!=="1b25f03d4f4d5b11f5c1a21677a815ce00ffb65524158ced39c2c3b17e007db2")throw Error("cursor preimage changed");
if(existsSync(emitter)||existsSync(axis)||existsSync(tests))throw Error("proposed owner already exists");
const body=readFileSync(resolve(import.meta.dirname,"native-revolve-funded-emitter.rs"),"utf8"),axisBody=readFileSync(resolve(import.meta.dirname,"native-revolve-axis-frontier.rs"),"utf8"),testBody=readFileSync(resolve(import.meta.dirname,"native-revolve-funded-emitter-tests.rs"),"utf8");
let after=one(original,'#[path="🔺️tessellation/🦀️.rs"]mod tessellation;','#[path="🔺️tessellation/🦀️.rs"]mod tessellation;\n#[path="🔄️revolve/🦀️.rs"]mod revolve;\n#[path="🔄️revolve/axis.rs"]mod revolve_axis;');
after=one(after,'   11|12=>self.run_tessellation(read,current,entity.unwrap())?,','   11|12=>self.run_tessellation(read,current,entity.unwrap())?,\n   13=>self.run_revolve_axis(current,entity.unwrap())?,');
after=one(after,'  if self.work>=self.request.limits.work{return Err("preparation-work-limit")}\n  if self.points.is_none()', '  if self.advance_revolve_output(turn)?{return Ok(())}\n  if self.work>=self.request.limits.work{return Err("preparation-work-limit")}\n  if self.points.is_none()');
export const updates=new Map([[main,after],[emitter,body],[axis,axisBody],[tests,testBody]]);
export const plan=[...updates].map(([file,text])=>({file:relative(process.cwd(),file),before:file===main?current:null,after:hash(text),bytes:Buffer.byteLength(text)}));
if(import.meta.main)console.log(JSON.stringify({version:1,scope:"inert-output-and-axis-only",reachableFromSource:false,plan},null,2));
