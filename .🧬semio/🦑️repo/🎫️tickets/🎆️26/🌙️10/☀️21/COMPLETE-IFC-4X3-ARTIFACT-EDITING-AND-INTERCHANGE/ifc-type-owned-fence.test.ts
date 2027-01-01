/** 🧪 Checks currentness of privately captured bounded type-preview graphs. */
import {test,expect} from "bun:test";
import Ajv from "ajv";
import {parseIfc4x3Step,ifcReal} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";
import {makeIfcTexturePreviewFixture} from "./ifc-texture-preview-fixture.ts";
import {prepareOwnedTypePreview,prepareOwnedTypeLoader} from "./ifc-type-owned-fence.ts";
import limits from "./ifc-type-owned-fence-case.json";
import schema from "./ifc-type-owned-fence.schema.json";
test("owned preview detects in-place source mutation and preserves its private capture",async()=>{
 expect(new Ajv({strict:true}).validate(schema,limits)).toBe(true);
 const snapshot=await parseIfc4x3Step((await makeIfcTexturePreviewFixture()).toString()),controller=new AbortController();let revision=1;
 const handle=await prepareOwnedTypePreview(snapshot,43n,{signal:controller.signal,isCurrent:()=>revision===1});
 expect(handle).toBeDefined();expect(handle!.current()).toBe(true);expect(handle!.meshes.length).toBeGreaterThan(0);
 const samples:number[]=[];let refused=0;for(let i=0;i<20;i++){const start=performance.now();if(!handle!.current())refused++;samples.push(performance.now()-start)}samples.sort((a,b)=>a-b);console.log("small-graph currentness ms p50/max and refusals",samples[10]!.toFixed(2),samples[19]!.toFixed(2),refused);
 const entity=snapshot.entities.find(e=>e.id===49n)!,old=entity.args[0];entity.args[0]={kind:"aggregate",value:[]};
 expect(handle!.current()).toBe(false);entity.args[0]=old;expect(handle!.current()).toBe(true);
 revision=2;expect(handle!.current()).toBe(false);
});
test("asynchronous supersession never publishes an old request",async()=>{
 const snapshot=await parseIfc4x3Step((await makeIfcTexturePreviewFixture()).toString()),controller=new AbortController();let revision=1;
 const result=await prepareOwnedTypePreview(snapshot,43n,{signal:controller.signal,isCurrent:()=>revision===1,progress(p){if(p.phase==="type-triangulation")revision=2},batchSize:1});
 expect(revision).toBe(2);expect(result).toBeUndefined();
});
test("large or accessor-driven graphs fail closed without side effects",async()=>{
 const snapshot=await parseIfc4x3Step((await makeIfcTexturePreviewFixture()).toString()),controller=new AbortController(),evil={...snapshot,extra:[] as number[]};evil.extra=Array.from({length:5000},()=>1);
 expect(await prepareOwnedTypePreview(evil,43n,{signal:controller.signal,isCurrent:()=>true})).toBeUndefined();
 let invoked=false;Object.defineProperty(snapshot,"evil",{get(){invoked=true;return 5},enumerable:true});expect(await prepareOwnedTypePreview(snapshot,43n,{signal:controller.signal,isCurrent:()=>true})).toBeUndefined();expect(invoked).toBe(false);
});

test("loader supersession while history read is pending cannot publish",async()=>{
 const snapshot=await parseIfc4x3Step((await makeIfcTexturePreviewFixture()).toString()),controller=new AbortController();let revision=1,release!:(value:typeof snapshot)=>void;
 const pending=new Promise<typeof snapshot>(resolve=>{release=resolve}),job=prepareOwnedTypeLoader(()=>pending,43n,{signal:controller.signal,isCurrent:()=>revision===1});
 revision=2;release(snapshot);expect(await job).toBeUndefined();
});
test("cancellation during the real preview rejects before publication",async()=>{
 const snapshot=await parseIfc4x3Step((await makeIfcTexturePreviewFixture()).toString()),controller=new AbortController();let saw=false;
 await expect(prepareOwnedTypeLoader(async()=>snapshot,43n,{signal:controller.signal,isCurrent:()=>true,batchSize:1,progress(p){if(p.phase==="type-triangulation"&&p.completed>2){saw=true;controller.abort()}}})).rejects.toThrow();expect(saw).toBe(true);
});
