import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFile} from "node:fs/promises";
import {join} from "node:path";
import {runBimIfcSuccessorHandoffV1,ifcSuccessorReviewPinV1,ifcSuccessorReviewNameV1} from "./bim-ifc-successor-handoff.ts";
import {establishedNativeFollowups} from "./bim-release-successor.ts";
import {repairedSuccessorSourceLayersV1} from "./bim-repaired-release-layers.ts";
import {ifcSuccessorNamesV1} from "./bim-ifc-successor-preflight.ts";

const folder=import.meta.dir,root=join(folder,"🗑️generated"),workspace=process.cwd();
const digest=(bytes:Uint8Array)=>Bun.SHA256.hash(bytes,"hex"),pin=(n:number)=>n.toString(16).padStart(64,"0"),encode=(value:unknown)=>Buffer.from(JSON.stringify(value));
async function setup(){
 const selection=JSON.parse((await readFile(join(root,"bim-release-selection-r09.json"))).toString()),anchor=JSON.parse((await readFile(join(root,"anw-source.json"))).toString()),reportPin=digest(await readFile(join(root,"bim-lock-verification-frozen-anw-pre-landing.json")));
 const layers=repairedSuccessorSourceLayersV1(folder,selection.reviewPin),map=new Map<string,Uint8Array>(),calls:string[]=[],candidatePin=pin(90);let locked=false;const runtime={sourceCut:pin(12),componentSha256:pin(13),releaseSha256:pin(14)};let scopeCache:{sourcePin:string;candidatePin:string;buildPin:string;receipt:{path:string;pin:string}}|undefined;
 const first={schema:"semio.bim.candidate-source/v1",digest:pin(20),origin:"/tmp/owned-origin",root:"/tmp/owned-root",sourceCut:anchor.sourceCut,closure:anchor.closure,reportPin,reviewPin:"f798f3a0fbe288014e0e2a422db3cff93ed65a205c8d045b582696cebc412f5a",followups:[...establishedNativeFollowups]};
 let parentBytes=encode(first),parent:any=first;map.set(join(root,"bim-candidate-source.json"),parentBytes);
 function next(previous:Buffer,prior:any,reviewPin:string,index:number){
  const receipt=pin(100+index);return {...prior,digest:pin(30+index),followups:[...prior.followups,receipt],sourceLayer:{parentReceipt:digest(previous),parentDigest:prior.digest,reviewReceipt:reviewPin,receipt,closure:pin(200+index)}};
 }
 for(const [index,layer] of layers.slice(0,5).entries()){parent=next(parentBytes,parent,layer.reviewPin,index);parentBytes=encode(parent);map.set(layer.output,parentBytes)}
 const previewPin=digest(parentBytes),outputs=[join(root,ifcSuccessorNamesV1.overlay),join(root,ifcSuccessorNamesV1.final)];
 const privatePaths=[join(root,"bim-candidate-source.json"),...layers.slice(0,5).map(layer=>layer.output),...outputs];
 const read=async(path:string)=>{if(map.has(path))return map.get(path);if(privatePaths.includes(path))return undefined;try{return await readFile(path)}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return undefined;throw error}};
 const ports={
  read,
  async lease<T>(path:string,body:()=>Promise<T>){expect(path).toBe(join(root,"bim-lock-continuation-owner"));expect(locked).toBe(false);locked=true;try{return await body()}finally{locked=false}},
  async execute(script:string,args:string[]){expect(locked).toBe(true);calls.push(script+":"+args[4]);const previous=await read(args[0]!);if(!previous)throw Error("missing fake parent");const result=next(Buffer.from(previous),JSON.parse(Buffer.from(previous).toString()),args[3]!,args[4]===outputs[0]?5:6);map.set(args[4]!,encode(result))},
  async artifacts(sourcePin:string){expect(locked).toBe(true);calls.push("artifacts:"+sourcePin);return {candidatePin,build:{pin:pin(91)},...runtime}},
  async scopeRead(input:{sourcePin:string;candidatePin:string;buildPin:string}){expect(locked).toBe(true);expect(input).toHaveProperty("expectedRuntime",runtime);calls.push("scope-read:"+input.sourcePin);if(!scopeCache)return undefined;expect(input.sourcePin).toBe(scopeCache.sourcePin);expect(input.candidatePin).toBe(scopeCache.candidatePin);expect(input.buildPin).toBe(scopeCache.buildPin);return scopeCache.receipt},
  async scopePublish(input:{sourcePin:string;candidatePin:string;buildPin:string},proofs:{column:{path:string;pin:string};slab:{path:string;pin:string};section:{path:string;pin:string};wall:{path:string;pin:string};beam:{path:string;pin:string};opening:{path:string;pin:string};roof:{path:string;pin:string}}){expect(locked).toBe(true);expect(input).toHaveProperty("expectedRuntime",runtime);expect(proofs.column.pin).toBe(pin(92));expect(proofs.slab.pin).toBe(pin(93));expect(proofs.section.pin).toBe(pin(95));expect(proofs.wall.pin).toBe(pin(96));expect(proofs.beam.pin).toBe(pin(97));expect(proofs.opening.pin).toBe(pin(98));expect(proofs.roof.pin).toBe(pin(99));calls.push("scope-publish:"+input.sourcePin);const receipt={path:join(root,"scope-evidence.json"),pin:pin(94)};scopeCache={sourcePin:input.sourcePin,candidatePin:input.candidatePin,buildPin:input.buildPin,receipt};return receipt},
  async evidence(sourcePin:string){expect(locked).toBe(true);calls.push("evidence:"+sourcePin)},
  async column(sourcePin:string,candidate:string){expect(locked).toBe(true);expect(candidate).toBe(candidatePin);calls.push("column:"+sourcePin);return {path:join(root,"column-proof.json"),pin:pin(92)}},
  async slab(sourcePin:string,candidate:string){expect(locked).toBe(true);expect(candidate).toBe(candidatePin);calls.push("slab:"+sourcePin);return {path:join(root,"slab-proof.json"),pin:pin(93)}},
  async section(sourcePin:string,candidate:string){expect(locked).toBe(true);expect(candidate).toBe(candidatePin);calls.push("section:"+sourcePin);return {path:join(root,"section-proof.json"),pin:pin(95)}},
  async wall(sourcePin:string,candidate:string){expect(locked).toBe(true);expect(candidate).toBe(candidatePin);calls.push("wall:"+sourcePin);return {path:join(root,"wall-proof.json"),pin:pin(96)}},
  async beam(sourcePin:string,candidate:string){expect(locked).toBe(true);expect(candidate).toBe(candidatePin);calls.push("beam:"+sourcePin);return {path:join(root,"beam-proof.json"),pin:pin(97)}},
  async opening(sourcePin:string,candidate:string){expect(locked).toBe(true);expect(candidate).toBe(candidatePin);calls.push("opening:"+sourcePin);return {path:join(root,"opening-proof.json"),pin:pin(98)}},
  async roof(sourcePin:string,candidate:string){expect(locked).toBe(true);expect(candidate).toBe(candidatePin);calls.push("roof:"+sourcePin);return {path:join(root,"roof-proof.json"),pin:pin(99)}},
 };
 return {input:{folder,workspace,previewPin,signal:new AbortController().signal},ports,map,calls,outputs,layers,candidatePin};
}
test("guarded handoff reuses five published layers and runs all seven scoped proofs",async()=>{
 const h=await setup(),result=await runBimIfcSuccessorHandoffV1(h.input,h.ports);
 expect(result.reviewPin).toBe(ifcSuccessorReviewPinV1);expect(result.candidatePin).toBe(h.candidatePin);expect(h.calls.slice(0,2)).toEqual(h.outputs.map(path=>"bim-candidate-layer.ts:"+path));
 expect(h.calls.slice(2).map(x=>x.split(":")[0])).toEqual(["artifacts","scope-read","column","slab","section","wall","beam","opening","roof","scope-publish","evidence"]);
 using db=new Database(":memory:");expect((db.query("SELECT ?1 + ?2 = 12 AS ok").get(5,7) as {ok:number}).ok).toBe(1);
 const firstCount=h.calls.length;const resumed=await runBimIfcSuccessorHandoffV1(h.input,h.ports);expect(resumed.sourcePin).toBe(result.sourcePin);
 expect(h.calls.slice(firstCount).map(x=>x.split(":")[0])).toEqual(["artifacts","scope-read","evidence"]);
});
test("handoff stops before any work for missing, stale or unapproved inputs",async()=>{
 for(const mode of ["missing-preview","missing-prior","stale-pin","review-mutated","aborted"]){
  const h=await setup();let input=h.input;
  if(mode==="missing-preview")h.map.delete(h.layers[4]!.output);
  if(mode==="missing-prior")h.map.delete(h.layers[3]!.output);
  if(mode==="stale-pin")input={...input,previewPin:pin(777)};
  if(mode==="review-mutated")h.map.set(join(root,ifcSuccessorReviewNameV1),Buffer.from("{}"));
  if(mode==="aborted"){const controller=new AbortController();controller.abort(Error("cancelled"));input={...input,signal:controller.signal}}
  await expect(runBimIfcSuccessorHandoffV1(input,h.ports)).rejects.toThrow();expect(h.calls,mode).toEqual([]);
 }
});
test("tampered existing IFC output is never reused",async()=>{
 const h=await setup();h.map.set(h.outputs[1]!,Buffer.from("{}"));
 await expect(runBimIfcSuccessorHandoffV1(h.input,h.ports)).rejects.toThrow("no overlay parent");expect(h.calls).toEqual([]);
});

test("failed scoped proof never publishes shared evidence",async()=>{
 const h=await setup();h.ports.slab=async()=>{h.calls.push("slab-refused");throw Error("slab check failed")};
 await expect(runBimIfcSuccessorHandoffV1(h.input,h.ports)).rejects.toThrow("slab check failed");
 expect(h.calls.map(x=>x.split(":")[0])).toEqual(["bim-candidate-layer.ts","bim-candidate-layer.ts","artifacts","scope-read","column","slab-refused"]);
});

test("invalid incumbent scope evidence fails closed before proofs or shared evidence",async()=>{
 const h=await setup();h.ports.scopeRead=async()=>{h.calls.push("scope-invalid");throw Error("scope receipt mismatch")};
 await expect(runBimIfcSuccessorHandoffV1(h.input,h.ports)).rejects.toThrow("scope receipt mismatch");
 expect(h.calls.map(x=>x.split(":")[0])).toEqual(["bim-candidate-layer.ts","bim-candidate-layer.ts","artifacts","scope-invalid"]);
});
test("failed scope publication never publishes shared evidence",async()=>{
 const h=await setup();h.ports.scopePublish=async()=>{h.calls.push("scope-refused");throw Error("scope proof mismatch")};
 await expect(runBimIfcSuccessorHandoffV1(h.input,h.ports)).rejects.toThrow("scope proof mismatch");
 expect(h.calls.map(x=>x.split(":")[0])).toEqual(["bim-candidate-layer.ts","bim-candidate-layer.ts","artifacts","scope-read","column","slab","section","wall","beam","opening","roof","scope-refused"]);
});

test("a malformed scoped proof pointer never reaches publication",async()=>{
 const h=await setup();h.ports.column=async()=>{h.calls.push("bad-column");return {path:"relative-proof.json",pin:"bad"}};
 await expect(runBimIfcSuccessorHandoffV1(h.input,h.ports)).rejects.toThrow("Invalid IFC scope receipt");
 expect(h.calls.map(x=>x.split(":")[0])).toEqual(["bim-candidate-layer.ts","bim-candidate-layer.ts","artifacts","scope-read","bad-column"]);
});

test("failed Section pagination proof cannot publish checkpoint or evidence",async()=>{
 const h=await setup();h.ports.section=async()=>{h.calls.push("section-refused");throw Error("Section pagination failed")};
 await expect(runBimIfcSuccessorHandoffV1(h.input,h.ports)).rejects.toThrow("Section pagination failed");
 expect(h.calls.map(x=>x.split(":")[0])).toEqual(["bim-candidate-layer.ts","bim-candidate-layer.ts","artifacts","scope-read","column","slab","section-refused"]);
});
test("malformed Section proof pointer cannot publish checkpoint or evidence",async()=>{
 const h=await setup();h.ports.section=async()=>{h.calls.push("section-invalid");return {path:"relative-section.json",pin:"bad"}};
 await expect(runBimIfcSuccessorHandoffV1(h.input,h.ports)).rejects.toThrow("Invalid IFC scope receipt");
 expect(h.calls.map(x=>x.split(":")[0])).toEqual(["bim-candidate-layer.ts","bim-candidate-layer.ts","artifacts","scope-read","column","slab","section-invalid"]);
});

test("a failed wall body proof cannot publish checkpoint or evidence",async()=>{
 const h=await setup();
 h.ports.wall=async()=>{h.calls.push("wall-refused");throw Error("Wall placement failed")};
 await expect(runBimIfcSuccessorHandoffV1(h.input,h.ports)).rejects.toThrow("Wall placement failed");
 expect(h.calls.map(x=>x.split(":")[0])).toEqual(["bim-candidate-layer.ts","bim-candidate-layer.ts","artifacts","scope-read","column","slab","section","wall-refused"]);
});

test("a failed beam body proof cannot publish checkpoint or evidence",async()=>{
 const h=await setup();
 h.ports.beam=async()=>{h.calls.push("beam-refused");throw Error("Beam placement failed")};
 await expect(runBimIfcSuccessorHandoffV1(h.input,h.ports)).rejects.toThrow("Beam placement failed");
 expect(h.calls.map(x=>x.split(":")[0])).toEqual(["bim-candidate-layer.ts","bim-candidate-layer.ts","artifacts","scope-read","column","slab","section","wall","beam-refused"]);
});

test("a failed opening body proof cannot publish checkpoint or evidence",async()=>{
 const h=await setup();
 h.ports.opening=async()=>{h.calls.push("opening-refused");throw Error("Opening placement failed")};
 await expect(runBimIfcSuccessorHandoffV1(h.input,h.ports)).rejects.toThrow("Opening placement failed");
 expect(h.calls.map(x=>x.split(":")[0])).toEqual(["bim-candidate-layer.ts","bim-candidate-layer.ts","artifacts","scope-read","column","slab","section","wall","beam","opening-refused"]);
});

test("a failed roof body proof cannot publish checkpoint or evidence",async()=>{
 const h=await setup();
 h.ports.roof=async()=>{h.calls.push("roof-refused");throw Error("Roof placement failed")};
 await expect(runBimIfcSuccessorHandoffV1(h.input,h.ports)).rejects.toThrow("Roof placement failed");
 expect(h.calls.map(x=>x.split(":")[0])).toEqual(["bim-candidate-layer.ts","bim-candidate-layer.ts","artifacts","scope-read","column","slab","section","wall","beam","opening","roof-refused"]);
});
