import {plugin} from "bun";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {createHash} from "node:crypto";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import assert from "node:assert/strict";
import fixture from "./cas-401-method-fixture.json" with {type:"json"};
import spec from "./cas-401-overlay-spec.json" with {type:"json"};
const base=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution"),rows=Object.fromEntries(Object.entries(spec).map(([p,v])=>[resolve(p),v]));
plugin({name:"diagnostic-overlay",setup(build){build.onLoad({filter:/\/(?:🗄️content\/🟦️\.ts|🛰️remote-operation\/🔌️client\/🟦️\.ts|🛰️remote-operation\/🧬️schema\/🔣️\.json)$/},async args=>{const row=rows[args.path];assert.ok(row,`unexpected overlay path: ${args.path}`);let source=readFileSync(args.path,"utf8");assert.equal(createHash("sha256").update(source).digest("hex"),row.pre);if(process.env.CAS_401_BASELINE!=="1"){for(const [before,after] of row.replacements){assert.equal(source.split(before).length,2);source=source.replace(before,after);}assert.equal(createHash("sha256").update(source).digest("hex"),row.post);}return args.path.endsWith(".json")?{contents:"export default "+source,loader:"js"}:{contents:source,loader:"ts"};});}});
const load=(path:string)=>import(pathToFileURL(joinBase(path)).href),joinBase=(path:string)=>resolve(base,path);
const {httpRemoteExecutionContentV1}=await load("🗄️content/🟦️.ts").catch(e=>{throw Error("content import",{cause:e})}),{runRemoteOperationV1}=await load("🚀️offload/🛰️remote-operation/🔌️client/🟦️.ts").catch(e=>{throw Error("client import",{cause:e})});
const schema=(await load("🚀️offload/🛰️remote-operation/🧬️schema/🔣️.json")).default,validate=new Ajv({strict:false}).compile(schema.definitions.Fault);
using db=new Database(":memory:");const oracle=db.query("select case when ? = 401 and ? != ? then 1 else 0 end as shown"),checked=[];
for(const row of fixture.cases){
 let executed=0;const digest={hash:fixture.address.slice(4),size:1};
 const content=httpRemoteExecutionContentV1({endpoint:"http://store.invalid",retries:0,token:"fixture-token-never-print",fetch:Object.assign(async()=>new Response("secret-body-never-print",{status:row.status}),{preconnect:fetch.preconnect})});
 const request=()=>row.operation==="has"?content.has("",digest.hash):row.operation==="read"?content.read("",digest):row.operation==="write"?content.write("",digest,new Uint8Array([1])):content.readActionResult("",digest.hash);
 const outcome=await runRemoteOperationV1({root:".",memoRoot:".",environment:{},id:"leases status",platform:"linux-x64",arguments:{},target:{kind:"worker",name:"worker"},budget:{seconds:30,memoryMegabytes:512},language:"en",ports:{replica:{origin:"requester",cut:async()=>({}),ready:async()=>({ready:true,detail:""}),digest:()=>"",peers:async()=>["worker"]},openSession:async()=>({endpoint:"http://scheduler.invalid",content,instance:"",token:undefined,executionToken:undefined,workspace:undefined}),ship:async()=>{await request();throw Error("expected refusal");},execute:async()=>{executed++;throw Error("unexpected execution");}}});
 assert.equal(outcome.kind,"fault");assert.ok(validate(outcome.fault),JSON.stringify(validate.errors));assert.equal(executed,0);
 const expected=Boolean((oracle.get(row.status,row.operation,"action") as {shown:number}).shown);assert.equal(expected,row.shown);
 for(const text of [outcome.fault.en,outcome.fault.de]){assert.equal(text.includes(`${row.method} ${fixture.address}`),expected,row.operation);assert.ok(!text.includes("fixture-token-never-print"));if(row.status===401)assert.ok(!text.includes("secret-body-never-print"));}
 checked.push({operation:row.operation,status:row.status,method:row.method,shown:expected});
}
console.log(JSON.stringify({checked}));
