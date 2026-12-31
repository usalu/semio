/** 🧪 Proves unordered IFC4 wall quantities through the transaction and WebIFC. */
import {expect,test} from "bun:test";
import {createRequire} from "node:module";
import {dirname,resolve} from "node:path";
import cases from "./IFC4-QUANTITY-SET-CASES.json";
import {updates as r341} from "./ifc-standalone-r341-portable.ts";
import {quantitySetUpdates} from "./ifc4-quantity-set-overlay.ts";
import {wallQuantityProofPath} from "./ifc4-rail-proof-passes.ts";
import {railWorkerPath} from "./ifc4-rail-depth-transport.ts";
import {buildRailMmFixture} from "./ifc4-rail-mm-fixture.ts";
const updates=quantitySetUpdates(r341);
Bun.plugin({name:"quantity-set",setup(builder){for(const [file,contents] of updates){const escaped=file.replace(/[.*+?^${}()|[\]\\]/g,"\\$&");builder.onLoad({filter:new RegExp("^"+escaped+"$")},()=>({contents,loader:"ts",resolveDir:dirname(file)}))}}});
const {planRailDepth}=await import(wallQuantityProofPath);
const control={signal:new AbortController().signal,yieldControl:async()=>{},progress:()=>{}};
const original="("+cases.canonical.map(n=>"#"+n).join(",")+")";
function permute(source:string,order:number[]){expect(source.split(original)).toHaveLength(2);return source.replace(original,"("+order.map(n=>"#"+n).join(",")+")")}
const scope=globalThis as any,previous=Object.getOwnPropertyDescriptor(scope,"onmessage");await import(railWorkerPath);const receive=scope.onmessage;if(previous)Object.defineProperty(scope,"onmessage",previous);else delete scope.onmessage;
async function send(data:any){const prior=Object.getOwnPropertyDescriptor(scope,"postMessage"),messages:any[]=[];scope.postMessage=(m:any)=>messages.push(m);try{await receive({data});const r=messages.filter(m=>m.kind!=="progress").at(-1);if(r?.kind==="error")throw Error(r.message);return r}finally{if(prior)Object.defineProperty(scope,"postMessage",prior);else delete scope.postMessage}}
test("permutations retain authored SET and canonical six-token transaction",async()=>{
 const fixture=await buildRailMmFixture();
 for(const source of [fixture.metres,fixture.before])for(const order of cases.orderings){const before=permute(source,order),expected=permute(source===fixture.metres?(await planRailDepth(fixture.metres,219n,"3.5",control)).after:fixture.after,order),value=source===fixture.metres?"3.5":"3500.";const plan=await planRailDepth(before,219n,value,control);expect(plan.quantityIds.map(Number)).toEqual(cases.canonical);expect(plan.fields.map((f:any)=>Number(f.id))).toEqual(cases.fields);expect(plan.after).toBe(expected);expect((await planRailDepth(plan.after,219n,source===fixture.metres?"2.8":"2800.",control)).after).toBe(before)}
 const before=permute(fixture.before,cases.orderings[1]),after=permute(fixture.after,cases.orderings[1]),source=new Blob([before]);const opened=await send({kind:"open",edition:"IFC4",source,preview:false,replay:[]}),revision=opened.state.revision;const prepared=await send({kind:"prepare-wall-depth",revision,product:219n,value:"3500."});expect(await (await send({kind:"export",revision})).file.text()).toBe(before);const changed=await send({kind:"commit-wall-depth",revision,token:prepared.token});const output=await (await send({kind:"export",revision:changed.state.revision})).file.text();expect(output).toBe(after);const undo=await send({kind:"prepare-wall-depth-history",revision:changed.state.revision,direction:"undo"}),undone=await send({kind:"commit-wall-depth",revision:changed.state.revision,token:undo.token});expect(await (await send({kind:"export",revision:undone.state.revision})).file.text()).toBe(before);
 const module=createRequire(import.meta.url)(resolve(import.meta.dirname,"🗑️generated/web-ifc-proof/web-ifc-api-node.js")),api=new module.IfcAPI();await api.Init();const model=api.OpenModel(new TextEncoder().encode(output));try{expect(api.GetLine(model,633).Quantities.map((x:any)=>x.value)).toEqual(cases.orderings[1]);for(const [id,field,value] of [[627,"LengthValue",3500],[629,"AreaValue",28],[630,"AreaValue",28],[631,"VolumeValue",8.4],[632,"VolumeValue",8.4]] as const)expect(api.GetLine(model,id)[field].value).toBe(value);const mesh=api.GetFlatMesh(model,219);expect(mesh.geometries.size()).toBe(1);mesh.geometries.delete()}finally{api.CloseModel(model)}
},60000);
test("ambiguous, missing, extra, aliased, wrong type and unit sets are refused",async()=>{const {before}=await buildRailMmFixture();const changes:[[string,string],...Array<[string,string]>]=[[original,"("+cases.canonical.slice(0,7).map(n=>"#"+n).join(",")+")"],[original,original.slice(0,-1)+",#625)"],["#632)","#631)"],["'NetVolume'","'GrossVolume'"],["'NetVolume'","'NetVol'"],["IFCQUANTITYVOLUME('NetVolume'","IFCQUANTITYAREA('NetVolume'"],["'NetVolume',$,$,","'NetVolume',$,#92,"]];for(const [a,b] of changes){expect(before).toContain(a);await expect(planRailDepth(before.replace(a,b),219n,"3500.",control)).rejects.toThrow()}});
test("overlay composes installed and R341 and refuses drift",()=>{expect(quantitySetUpdates().has(wallQuantityProofPath)).toBe(true);expect(updates.size).toBe(r341.size);expect(()=>quantitySetUpdates(new Map([[wallQuantityProofPath,"drift"]]))).toThrow()});
