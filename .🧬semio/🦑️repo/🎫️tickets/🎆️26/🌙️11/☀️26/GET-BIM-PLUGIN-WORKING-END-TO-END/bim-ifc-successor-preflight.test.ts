import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFile} from "node:fs/promises";
import {join} from "node:path";
import Ajv from "ajv";
import {inspectBimIfcSuccessorV1,ifcSuccessorNamesV1,ifcSuccessorDraftPinV1} from "./bim-ifc-successor-preflight.ts";
import {bimIfcPreviewReviewPinV1,bimReleaseToolingReviewPinV1} from "./bim-candidate-source-run.ts";
import {bimFinalSourceNamesV1,selectBimFinalSourceV1} from "./bim-final-source.ts";
import schema from "./bim-source-layer-review.schema.json";

const dir=import.meta.dir,root=join(dir,"🗑️generated"),draft=join(root,"bim-release-review-r09-column-c072277ebc81-5696d0f186e5-3e4ca14e6a7d-59ed9ce01a54.json"),tooling=join(dir,"bim-tooling-projection-layer-review.json");
const hash=(value:Uint8Array)=>Bun.SHA256.hash(value,"hex");
const pin=(digit:string)=>digit.repeat(64);
const bytes=(value:unknown)=>Buffer.from(JSON.stringify(value));
function parents(){
 const common={schema:"semio.bim.candidate-source/v1",origin:"/tmp/origin",root:"/tmp/root",sourceCut:pin("1"),closure:pin("2"),reportPin:pin("3"),reviewPin:pin("4")};
 const prior={...common,digest:pin("5"),followups:Array.from({length:9},(_,i)=>i.toString(16).repeat(64))};
 const priorBytes=bytes(prior),source={...common,digest:pin("6"),followups:[...prior.followups,pin("7")],sourceLayer:{parentReceipt:hash(priorBytes),parentDigest:prior.digest,reviewReceipt:bimIfcPreviewReviewPinV1,receipt:pin("7"),closure:pin("8")}};
 return {priorBytes,previewBytes:bytes(source)};
}
async function harness(){
 const input={root,draftPath:draft,reviewPath:draft,reviewPin:ifcSuccessorDraftPinV1,toolingPath:tooling,reportPin:pin("3"),approvalPin:pin("4"),signal:new AbortController().signal};
 const map=new Map<string,Uint8Array>(),access:string[]=[];
 const read=async(path:string)=>{access.push(path);if(map.has(path))return map.get(path);if(path===draft||path===tooling||path.startsWith(join(root,"sheet-objects")+"/"))return new Uint8Array(await readFile(path));return undefined};
 return {input,map,access,read};
}
test("source-only planner waits for exact IFC preview and never writes",async()=>{
 const h=await harness(),first=await inspectBimIfcSuccessorV1(h.input,h.read);
 expect(first.status).toBe("waiting-parent");expect(h.access).not.toContain(join(root,...bimFinalSourceNamesV1.slice(0,1)));
 const {priorBytes,previewBytes}=parents();h.map.set(join(root,ifcSuccessorNamesV1.preceding),priorBytes);h.map.set(join(root,ifcSuccessorNamesV1.preview),previewBytes);
 expect((await inspectBimIfcSuccessorV1(h.input,h.read)).status).toBe("waiting-preview-pin");
 const plan=await inspectBimIfcSuccessorV1({...h.input,previewPin:hash(previewBytes)},h.read);
 expect(plan.status).toBe("preflight-only");
 if(plan.status!=="preflight-only")throw Error("Expected preflight");
 expect(plan.steps.map(step=>step.script)).toEqual(["bim-candidate-layer.ts","bim-candidate-layer.ts"]);
 expect(plan.steps[0]!.parentPin).toBe(hash(previewBytes));expect(plan.steps[1]!.reviewPin).toBe(bimReleaseToolingReviewPinV1);
 expect(plan.requiredSelector).toEqual({name:ifcSuccessorNamesV1.final,profile:"standard"});
 expect(plan.outputs[0]).not.toBe(join(root,bimFinalSourceNamesV1[0]));expect(plan.outputs[1]).toBe(join(root,ifcSuccessorNamesV1.final));
 using db=new Database(":memory:");expect((db.query("SELECT ?1 + 2 = ?2 AS ok").get(10,12) as {ok:number}).ok).toBe(1);
 expect(new Ajv().validate(schema,JSON.parse((await readFile(draft)).toString()))).toBe(true);
});
test("planner rejects changed parent, stale review, orphan and output collision",async()=>{
 const h=await harness(),{priorBytes,previewBytes}=parents();h.map.set(join(root,ifcSuccessorNamesV1.preceding),priorBytes);h.map.set(join(root,ifcSuccessorNamesV1.preview),previewBytes);
 await expect(inspectBimIfcSuccessorV1({...h.input,previewPin:pin("f")},h.read)).rejects.toThrow("receipt digest changed");
 await expect(inspectBimIfcSuccessorV1({...h.input,reviewPin:pin("f"),previewPin:hash(previewBytes)},h.read)).rejects.toThrow("Review digest changed");
 h.map.set(join(root,ifcSuccessorNamesV1.preceding),bytes({...JSON.parse(priorBytes.toString()),digest:pin("a")}));
 await expect(inspectBimIfcSuccessorV1({...h.input,previewPin:hash(previewBytes)},h.read)).rejects.toThrow("exact prior receipt");
 h.map.set(join(root,ifcSuccessorNamesV1.preceding),priorBytes);h.map.set(join(root,ifcSuccessorNamesV1.final),Buffer.from("occupied"));
 await expect(inspectBimIfcSuccessorV1({...h.input,previewPin:hash(previewBytes)},h.read)).rejects.toThrow("no overlay parent");
 const controller=new AbortController();controller.abort(Error("cancelled"));
 await expect(inspectBimIfcSuccessorV1({...h.input,signal:controller.signal},h.read)).rejects.toThrow("cancelled");
});
test("planner rejects a dropped reviewed path and a tampered object",async()=>{
 const h=await harness(),{priorBytes,previewBytes}=parents();h.map.set(join(root,ifcSuccessorNamesV1.preceding),priorBytes);h.map.set(join(root,ifcSuccessorNamesV1.preview),previewBytes);
 const review=JSON.parse((await readFile(draft)).toString());const first=review.changes[0];review.changes.shift();const changed=bytes(review),path=join(root,"test-future-review.json");h.map.set(path,changed);
 await expect(inspectBimIfcSuccessorV1({...h.input,reviewPath:path,reviewPin:hash(changed),previewPin:hash(previewBytes)},h.read)).rejects.toThrow("dropped or rebased");
 h.map.set(join(root,"sheet-objects",first.after),Buffer.from("tampered"));
 await expect(inspectBimIfcSuccessorV1({...h.input,previewPin:hash(previewBytes)},h.read)).rejects.toThrow("Missing reviewed object");
});
test("current selector recognizes only the exact independently named receipt",async()=>{
 const value=Buffer.from("candidate"),requested=hash(value),path=join(root,ifcSuccessorNamesV1.final);
 const found=await selectBimFinalSourceV1(root,requested,new AbortController().signal,async candidate=>candidate===path?value:undefined);
 expect(found.path).toBe(path);expect(found.profile).toBe("standard");
});
test("planner accepts only exact existing successor receipts on retry",async()=>{
 const h=await harness(),{priorBytes,previewBytes}=parents(),preview=JSON.parse(previewBytes.toString());
 h.map.set(join(root,ifcSuccessorNamesV1.preceding),priorBytes);h.map.set(join(root,ifcSuccessorNamesV1.preview),previewBytes);
 const make=(parentBytes:Buffer,parent:any,reviewPin:string,serial:string)=>bytes({...parent,digest:pin(serial),followups:[...parent.followups,pin("b")],sourceLayer:{parentReceipt:hash(parentBytes),parentDigest:parent.digest,reviewReceipt:reviewPin,receipt:pin("b"),closure:pin("c")}});
 const overlay=make(previewBytes,preview,ifcSuccessorDraftPinV1,"9"),final=make(overlay,JSON.parse(overlay.toString()),bimReleaseToolingReviewPinV1,"a");
 h.map.set(join(root,ifcSuccessorNamesV1.overlay),overlay);h.map.set(join(root,ifcSuccessorNamesV1.final),final);
 const result=await inspectBimIfcSuccessorV1({...h.input,previewPin:hash(previewBytes)},h.read);
 expect(result.status).toBe("preflight-only");if(result.status==="preflight-only")expect(result.existing).toEqual({overlay:true,final:true});
 h.map.set(join(root,ifcSuccessorNamesV1.final),make(overlay,JSON.parse(overlay.toString()),pin("f"),"a"));
 await expect(inspectBimIfcSuccessorV1({...h.input,previewPin:hash(previewBytes)},h.read)).rejects.toThrow("parent or review changed");
});
