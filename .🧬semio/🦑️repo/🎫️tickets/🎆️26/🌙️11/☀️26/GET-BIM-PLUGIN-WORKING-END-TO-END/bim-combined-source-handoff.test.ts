import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFile} from "node:fs/promises";
import {join} from "node:path";
import {runCombinedSourceHandoffV1,runCombinedSourceHandoffWithWatchLeaseV1} from "./bim-combined-source-handoff.ts";
import {establishedNativeFollowups} from "./bim-release-successor.ts";
import {repairedSuccessorSourceLayersV1} from "./bim-repaired-release-layers.ts";
import {schedulePlanV1} from "./bim-ifc-lturn-route-plan.ts";
const folder=import.meta.dir,root=join(folder,"\u{1f5d1}\uFE0Fgenerated"),workspace=process.cwd(),sha=(x:Uint8Array)=>Bun.SHA256.hash(x,"hex"),encode=(x:unknown)=>Buffer.from(JSON.stringify(x)),pin=(n:number)=>n.toString(16).padStart(64,"0");
async function fixture(){
 const selection=JSON.parse((await readFile(join(root,"bim-release-selection-r09.json"))).toString()),anchor=JSON.parse((await readFile(join(root,"anw-source.json"))).toString()),reportPin=sha(await readFile(join(root,"bim-lock-verification-frozen-anw-pre-landing.json")));
 const layers=repairedSuccessorSourceLayersV1(folder,selection.reviewPin),map=new Map<string,Uint8Array>(),calls:string[]=[],held:string[]=[];
 const base={schema:"semio.bim.candidate-source/v1",digest:pin(20),origin:join(root,"owned-origin"),root:join(root,"owned-root"),sourceCut:anchor.sourceCut,closure:anchor.closure,reportPin,reviewPin:"f798f3a0fbe288014e0e2a422db3cff93ed65a205c8d045b582696cebc412f5a",followups:[...establishedNativeFollowups]};
 let bytes=encode(base),parent:any=base;map.set(join(root,"bim-candidate-source.json"),bytes);
 const next=(before:Uint8Array,prior:any,reviewPin:string,n:number)=>{const receipt=pin(100+n);return {...prior,digest:pin(30+n),followups:[...prior.followups,receipt],sourceLayer:{parentReceipt:sha(before),parentDigest:prior.digest,reviewReceipt:reviewPin,receipt,closure:pin(200+n)}}};
 for(const [i,layer] of layers.slice(0,5).entries()){parent=next(bytes,parent,layer.reviewPin,i);bytes=encode(parent);map.set(layer.output,bytes)}
 const previewPin=sha(bytes),outputs=[join(root,schedulePlanV1.outline),join(root,schedulePlanV1.final)],privatePaths=[join(root,"bim-candidate-source.json"),...layers.slice(0,5).map(x=>x.output),...outputs];
 const read=async(path:string)=>{if(map.has(path))return map.get(path);if(privatePaths.includes(path))return undefined;try{return await readFile(path)}catch(e){if((e as NodeJS.ErrnoException).code==="ENOENT")return undefined;throw e}};
 const ports={read,async lease<T>(path:string,body:()=>Promise<T>){held.push(path);calls.push("lease:"+path);try{return await body()}finally{held.pop()}},async execute(script:string,args:string[]){expect(held.at(-1)).toBe(join(root,"bim-lock-continuation-owner"));calls.push("execute:"+args[4]);const previous=await read(args[0]!);expect(previous).toBeDefined();const index=outputs.indexOf(args[4]!);expect(index).toBeGreaterThanOrEqual(0);const out=next(previous!,JSON.parse(Buffer.from(previous!).toString()),args[3]!,index+5);map.set(args[4]!,encode(out))}};
 return {input:{folder,workspace,previewPin,signal:new AbortController().signal},ports,map,calls,outputs,layers};
}
test("combined handoff owns both leases in order and runs only its isolated last layers",async()=>{
 const h=await fixture(),out=await runCombinedSourceHandoffV1(h.input,h.ports);expect(out.sourcePath).toBe(h.outputs[1]);expect(h.calls).toEqual(["lease:"+join(root,"bim-ifc-successor-watch-owner"),"lease:"+join(root,"bim-lock-continuation-owner"),...h.outputs.map(x=>"execute:"+x)]);
 const n=h.calls.length;await runCombinedSourceHandoffV1(h.input,h.ports);expect(h.calls.slice(n).filter(x=>x.startsWith("execute:"))).toEqual([]);
 using db=new Database(":memory:");expect((db.query("select ?1=2 as ok").get(h.outputs.length) as {ok:number}).ok).toBe(1);
});
test("outer watch owner can lend the phase without reacquiring that lease",async()=>{const h=await fixture();await runCombinedSourceHandoffWithWatchLeaseV1(h.input,h.ports);expect(h.calls[0]).toBe("lease:"+join(root,"bim-lock-continuation-owner"));});
test("missing or stale preview, prior ancestry, review or cancellation prevent execution",async()=>{
 for(const mode of ["empty","stale","prior","review","aborted"]){const h=await fixture();let input=h.input;if(mode==="empty")input={...input,previewPin:""};if(mode==="stale")input={...input,previewPin:pin(999)};if(mode==="prior")h.map.delete(h.layers[3]!.output);if(mode==="review")h.map.set(join(root,schedulePlanV1.reviewName),Buffer.from("{}"));if(mode==="aborted"){const c=new AbortController();c.abort(Error("cancelled"));input={...input,signal:c.signal}}await expect(runCombinedSourceHandoffV1(input,h.ports)).rejects.toThrow();expect(h.calls.filter(x=>x.startsWith("execute:"))).toEqual([]);}
});

test("orphan output and wrong existing source parent are rejected without executing layers",async()=>{
 for(const mode of ["orphan","parent"]){const h=await fixture();
  if(mode==="orphan")h.map.set(h.outputs[1]!,Buffer.from("{}"));
  else {const preview=h.map.get(h.layers[4]!.output)!,p=JSON.parse(Buffer.from(preview).toString());h.map.set(h.outputs[0]!,encode({...p,sourceLayer:{parentReceipt:pin(999),parentDigest:p.digest,reviewReceipt:schedulePlanV1.review,receipt:pin(11),closure:pin(12)},followups:[...p.followups,pin(11)]}));}
  await expect(runCombinedSourceHandoffV1(h.input,h.ports)).rejects.toThrow();expect(h.calls.filter(x=>x.startsWith("execute:"))).toEqual([]);
 }
});

test("cancellation between final layers prevents the final source output",async()=>{
 const h=await fixture(),controller=new AbortController(),execute=h.ports.execute;h.ports.execute=async(script,args)=>{await execute(script,args);controller.abort(Error("cancel after overlay"))};
 await expect(runCombinedSourceHandoffV1({...h.input,signal:controller.signal},h.ports)).rejects.toThrow("cancel after overlay");expect(h.map.has(h.outputs[0]!)).toBe(true);expect(h.map.has(h.outputs[1]!)).toBe(false);
});
