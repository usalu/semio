/** 🧪 Proves native millimetre worker transaction and replay with exact source. */
import {expect,test} from "bun:test";
import {dirname} from "node:path";
import {updates,railWorkerPath} from "./ifc4-rail-mm-portable.ts";
import {buildRailMmFixture} from "./ifc4-rail-mm-fixture.ts";
Bun.plugin({name:"rail-mm",setup(builder){for(const [path,contents] of updates){const escaped=path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&");builder.onLoad({filter:new RegExp("^"+escaped+"$")},()=>({contents,loader:"ts",resolveDir:dirname(path)}))}}});
const scope=globalThis as any,previous=Object.getOwnPropertyDescriptor(scope,"onmessage");
await import(railWorkerPath);
const receive=scope.onmessage;
if(previous)Object.defineProperty(scope,"onmessage",previous);else delete scope.onmessage;
async function send(data:any){const prior=Object.getOwnPropertyDescriptor(scope,"postMessage"),messages:any[]=[];scope.postMessage=(m:any)=>messages.push(m);try{await receive({data});const r=messages.filter(m=>m.kind!=="progress").at(-1);if(r?.kind==="error")throw Error(r.message);return r}finally{if(prior)Object.defineProperty(scope,"postMessage",prior);else delete scope.postMessage}}
test("native mm inspection, atomic export, undo, redo and replay",async()=>{
 const {before,after}=await buildRailMmFixture(),source=new Blob([before]),open=await send({kind:"open",edition:"IFC4",source,preview:false,replay:[]}),revision=open.state.revision;
 const inspect=await send({kind:"wall-depth-inspection",revision,product:219n,requestId:"mm"});expect(inspect.value).toBe("2800.");expect(inspect.scale10).toBe(-3);
 const props=await send({kind:"properties",revision,product:219n,requestId:"mm-properties"});
 for(const [id,value,scale] of [[625n,8000,-3],[626n,300,-3],[627n,2800,-3],[628n,2.4,0],[629n,22.4,0],[630n,22.4,0],[631n,6.72,0],[632n,6.72,0]] as const)expect(props.rows.some((r:any)=>r.property===id&&r.value.kind==="quantity"&&Number(r.value.value)===value&&r.value.unit.scale10===scale&&!r.editable)).toBe(true);
 const prepared=await send({kind:"prepare-wall-depth",revision,product:219n,value:"3500."});expect(await (await send({kind:"export",revision})).file.text()).toBe(before);
 const changed=await send({kind:"commit-wall-depth",revision,token:prepared.token});expect(changed.change.fields).toBeUndefined();expect(await (await send({kind:"export",revision:changed.state.revision})).file.text()).toBe(after);
 const u=await send({kind:"prepare-wall-depth-history",revision:changed.state.revision,direction:"undo"}),undone=await send({kind:"commit-wall-depth",revision:changed.state.revision,token:u.token});expect(await (await send({kind:"export",revision:undone.state.revision})).file.text()).toBe(before);
 const r=await send({kind:"prepare-wall-depth-history",revision:undone.state.revision,direction:"redo"}),redone=await send({kind:"commit-wall-depth",revision:undone.state.revision,token:r.token});expect(await (await send({kind:"export",revision:redone.state.revision})).file.text()).toBe(after);
 const replay=await send({kind:"open",edition:"IFC4",source,preview:false,replay:[{kind:"setWallDepth",product:219n,value:"3500."},{kind:"undo"},{kind:"redo"}]});expect(await (await send({kind:"export",revision:replay.state.revision})).file.text()).toBe(after);
},60000);
