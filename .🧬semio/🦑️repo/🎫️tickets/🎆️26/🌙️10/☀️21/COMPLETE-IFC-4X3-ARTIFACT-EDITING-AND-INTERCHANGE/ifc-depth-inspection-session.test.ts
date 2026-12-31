/** 🧪 Exercises the read-only request fence through the edition session. */
import {expect,test} from "bun:test";
import {resolve,dirname} from "node:path";
import {inspectionTransportSources,edition} from "./ifc-depth-inspection-transport.ts";
if(process.env.IFC_INSPECT_DEPTH_OVERLAY==="1"){
const sources=inspectionTransportSources();
Bun.plugin({name:"depth-transport",setup(builder){builder.onLoad({filter:/edition[.]ts$/},({path})=>{const contents=sources.get(resolve(path));if(contents)return {contents,loader:"ts",resolveDir:dirname(path)}})}});
}
let mode="valid";const sent:any[]=[];
class WorkerStub{
 onmessage:any;onerror:any;onmessageerror:any;
 terminate(){}
 postMessage(data:any){
  sent.push(data);
  const response=data.kind==="open"?{kind:"opened",state:{revision:"r0",canUndo:false,canRedo:false},preview:{entities:[],meshes:[],findings:[],limited:false}}:data.kind==="column-depth-inspection"?{kind:"column-depth-inspection",revision:mode==="revision"?"r1":data.revision,requestId:mode==="request"?"other":data.requestId,product:mode==="product"?513n:data.product,solid:509n,representation:510n,editScope:mode==="invalid-scope"?"invalid":"depth",value:mode==="inch"?"120.":"3000.",unit:mode==="inch"||mode==="invalid-unit"?{kind:"conversion",symbol:"in",numerator:"127",denominator:mode==="inch"?"5000":"5001"}:{kind:"si",scale10:-3}}:undefined;
  if(response)queueMicrotask(()=>this.onmessage?.({data:response}));
 }
}
const {EditionSession}=await import(edition);
test("read is fenced to revision, request and product and leaves history and export alone",async()=>{
 const prior=globalThis.Worker,priorDocument=(globalThis as any).document;
 globalThis.Worker=WorkerStub as any;
 (globalThis as any).document={documentElement:{dataset:{ifcWorkerVersion:"0123456789abcdef"}}};
 const source=new Blob(["original"]),session=new EditionSession("IFC4",source);
 try{
  await session.open({});
  const result=await session.inspectColumnDepthAtRevision("r0",512n,"one",{});
  expect([result.value,result.unit,result.editScope]).toEqual(["3000.",{kind:"si",scale10:-3},"depth"]);
  mode="inch";
  const inches=await session.inspectColumnDepthAtRevision("r0",512n,"one",{});
  expect([inches.value,inches.unit]).toEqual(["120.",{kind:"conversion",symbol:"in",numerator:"127",denominator:"5000"}]);
  mode="invalid-scope";await expect(session.inspectColumnDepthAtRevision("r0",512n,"one",{})).rejects.toThrow("ifc.depth.scope");
  mode="invalid-unit";
  await expect(session.inspectColumnDepthAtRevision("r0",512n,"one",{})).rejects.toThrow("ifc.depth.unit");
  expect([session.revision,session.canUndo,session.canRedo]).toEqual(["r0",false,false]);
  expect(session.draftCommands()).toEqual([]);
  expect(await(await session.save({})).text()).toBe("original");
  for(mode of ["revision","request","product"])await expect(session.inspectColumnDepthAtRevision("r0",512n,"one",{})).rejects.toThrow("ifc.depth.stale");
  expect(sent.map(x=>x.kind)).toEqual(["open",...Array(7).fill("column-depth-inspection")]);
 }finally{session.close();globalThis.Worker=prior;(globalThis as any).document=priorDocument}
});
