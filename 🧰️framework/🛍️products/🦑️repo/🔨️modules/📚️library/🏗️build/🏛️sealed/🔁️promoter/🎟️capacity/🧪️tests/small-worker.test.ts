/** 🪫️ Contract: a machine that never has 2,048 MB free renews its tools in every path, one that has plenty still renews at full size; an independent SQLite model judges every admission.
 * @see ../🟦️.ts */
import{Database}from"bun:sqlite";
import{afterAll,expect,test}from"bun:test";
import{mkdtempSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{hostEstimateLineageV1,readHostEstimateStoreV1,recordHostOutcomeV1,updateHostEstimateStoreV1}from"../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📐️estimates/🟦️.ts";
import{HOST_CAPACITY_NOT_ADMITTED_CODE_V1}from"../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts";
import{BUILD_HOST_CAPACITY_POLICY_V1}from"../../../../🌡️host-capacity/🎛️control/🟦️.ts";
import{sealedErrorTextV1,sealedPolicyV1}from"../../../🟦️.ts";
import serves from"../../../../🌐️remote-execution/🚀️offload/🔬️checkout-test/🍽️serves/🧬️schema/🔣️.json"with{type:"json"};
import{startImplementationV1}from"../../../🚦️trampoline/🟦️.ts";
import{withBackgroundPromotionCapacityV1}from"../../../🚦️trampoline/🌡️background/🟦️.ts";
import{promoteVerifiedV1}from"../../../✅️verification/🏃️promote/🟦️.ts";
import{sizedPublicationV1,withSealedPromotionCapacityV1}from"../🟦️.ts";
import cases from"./small-worker.json"with{type:"json"};

const roots:string[]=[],fresh=()=>{const root=mkdtempSync(join(tmpdir(),"small-worker-"));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const rules={...sealedPolicyV1.promotion.verify.publication,degradeAfterMilliseconds:60,deferAfterMilliseconds:400};
const PUBLICATION="tooling-publication",STOPPED="tooling-publication-stopped",SECTIONS="tooling-publication-segmented";
const teach=(directory:string,name:string,peak:number,at:number)=>updateHostEstimateStoreV1(directory,BUILD_HOST_CAPACITY_POLICY_V1,store=>recordHostOutcomeV1(BUILD_HOST_CAPACITY_POLICY_V1,store,hostEstimateLineageV1("command",name),{operation:"command",jobs:1,peakMegabytes:peak,defaultMegabytes:2048,activeMilliseconds:1000,peakAtMilliseconds:1000,endedAtMs:at,keepPeak:true}),{now:Date.now});
const size=(directory:string,_environment:unknown,megabytes:number)=>sizedPublicationV1(directory,{SEMIO_HOST_CAPACITY_TOTAL_MEGABYTES:"16384"},megabytes);
const peaks=(directory:string,name:string)=>readHostEstimateStoreV1(directory).classes["command:"+name]?.samples.map(row=>row.peakMegabytes)??[];
const settled=async(check:()=>boolean)=>{for(let turn=0;turn<100&&!check();turn++)await new Promise(next=>setTimeout(next,10));};
const until=(signal:AbortSignal)=>new Promise<never>((_resolve,reject)=>{if(signal.aborted)reject(signal.reason);else signal.addEventListener("abort",()=>reject(signal.reason),{once:true});});

/** 🚪️ A gate like the real one: a reservation waits until it fits, a growth goes to the size its reservation was asked with and only the difference has to fit. */
function gate(free:number){
 const database=new Database(":memory:"),fits=database.query("select (?1-?2)<=?3 as fits"),grants=new Map<string,{reserved:number;wanted:number}>(),asked:number[]=[];let next=0;
 const admits=(wanted:number,held:number)=>Boolean((fits.get(wanted,held,free) as{fits:number}).fits);
 return{asked,
  reserve:(input:{megabytes?:number;quietMegabytes?:number;signal?:AbortSignal})=>{
   const id="g"+ ++next,megabytes=Math.min(input.quietMegabytes??input.megabytes!,input.megabytes!);asked.push(megabytes);
   const granted=admits(megabytes,0)?Promise.resolve({jobs:1,megabytes:input.megabytes!,environment:{SEMIO_HOST_CAPACITY_GRANT:id}}):until(input.signal!);
   grants.set(id,{reserved:megabytes,wanted:input.megabytes!});
   return{granted,release:()=>{grants.delete(id);},ended:async()=>{},serve:async()=>false,rebuild:async()=>false};
  },
  upgrade:async(signal:unknown,environment:Record<string,string|undefined>)=>{const grant=grants.get(environment.SEMIO_HOST_CAPACITY_GRANT!)!;if(grant.wanted<=grant.reserved)return"held" as const;asked.push(grant.wanted);if(!admits(grant.wanted,grant.reserved))return until(signal as AbortSignal);grant.reserved=grant.wanted;return"upgraded" as const;},
  read:(environment:Record<string,string|undefined>)=>{const id=environment.SEMIO_HOST_CAPACITY_GRANT,grant=id===undefined?undefined:grants.get(id);return grant?{id:id!,jobs:1,cpu:1,reservedMegabytes:grant.reserved,retainReservation:true}:undefined;},
 };
}
async function renew(directory:string,path:"grown"|"direct",host:ReturnType<typeof gate>,work:(learn:(peak:number,outgrown:boolean)=>void)=>void=()=>{}){
 let mode="";let learn:(peak:number,outgrown:boolean)=>void=()=>{};
 await withSealedPromotionCapacityV1({SEMIO_HOST_CAPACITY_DIRECTORY:directory},()=>{},undefined,async(_admitted,_stop,due)=>{await due();mode=due.mode();work(learn);},{rules,...path==="grown"?{phased:true,check:()=>256}:{},size,read:host.read as never,reserve:host.reserve as never,declare:()=>true,upgrade:host.upgrade as never,guard:async(_admitted,signal,_directory,report)=>{learn=report!;return{signal,close:()=>{}};}});
 return mode;
}

test.each(cases)("$name",async row=>{
 const directory=fresh(),now=Date.now();
 for(const peak of row.completed)await teach(directory,PUBLICATION,peak,now-1000);
 for(const peak of row.staleStops)await teach(directory,STOPPED,peak,now-2*86400000);
 const host=gate(row.freeMegabytes);
 expect(await renew(directory,row.path as "grown",host)).toBe(row.mode);
 expect(host.asked).toEqual(row.asked);
});

test("a section that outgrows its reservation is stopped, and the next one asks for more",async()=>{
 const directory=fresh();
 await expect(renew(directory,"grown",gate(1270),learn=>{learn(1300,true);throw Error("stopped by the memory guard");})).rejects.toThrow("stopped by the memory guard");
 await settled(()=>peaks(directory,SECTIONS).length>0);
 expect(peaks(directory,SECTIONS)).toEqual([1300]);
 expect(size(directory,{},1024)).toMatchObject({megabytes:1430,segmentMegabytes:1430,sections:true});
 expect(await renew(directory,"direct",gate(1600))).toBe("segmented");
});

test("a stopped full run sizes the next one only until it is old or a later run succeeded",async()=>{
 const directory=fresh(),now=Date.now();
 await teach(directory,STOPPED,1800,now-1000);
 expect(size(directory,{},1024)).toMatchObject({megabytes:1800,basis:"stopped"});
 await teach(directory,SECTIONS,795,now);
 expect(size(directory,{},1024)).toMatchObject({megabytes:875,segmentMegabytes:875,sections:true});
});

test("a renewal inside another booking publishes in sections when the booking holds one",async()=>{
 for(const[reserved,need,expected]of[[1270,1024,"segmented"],[256,1024,"segmented"],[4096,2048,"full"]]as const){
  const directory=fresh();let held:number=reserved,mode="";const declared:number[]=[];
  await teach(directory,PUBLICATION,need===2048?1900:700,Date.now());
  await withSealedPromotionCapacityV1({SEMIO_HOST_CAPACITY_GRANT:"parent",SEMIO_HOST_CAPACITY_DIRECTORY:directory},()=>{},undefined,async(_admitted,_stop,due)=>{mode=due.mode();},{rules,size:need===2048?size:()=>({megabytes:1024,segmentMegabytes:1024,capMegabytes:2048,basis:"flat",sections:true}),read:(()=>({id:"parent",cpu:1,jobs:1,reservedMegabytes:held})) as never,declare:(_environment,megabytes)=>{declared.push(megabytes);return true;},upgrade:(async()=>{const wanted=declared.at(-1)!;if(wanted-held>1270)throw Error("not free");held=Math.max(held,wanted);return"upgraded";}) as never});
  expect([mode,declared]).toEqual([expected,reserved<1024?[1024]:[]]);
 }
});

test("a background renewal asks for one section when its size is not free, and works in that mode",async()=>{
 const directory=fresh(),asked:number[]=[];let mode:string|undefined;
 await teach(directory,PUBLICATION,1900,Date.now());
 const ports={size,guard:async()=>undefined,admit:async(megabytes:number,_environment:unknown,work:(handle:never)=>Promise<unknown>)=>{asked.push(megabytes);if(megabytes>1270)throw Object.assign(Error("not admitted"),{code:HOST_CAPACITY_NOT_ADMITTED_CODE_V1});return work({bypassed:false,reservedMegabytes:megabytes,environment:{SEMIO_HOST_CAPACITY_GRANT:"background",SEMIO_HOST_CAPACITY_DIRECTORY:directory}} as never);}};
 await (withBackgroundPromotionCapacityV1 as (...args:unknown[])=>Promise<unknown>)({SEMIO_HOST_CAPACITY_DIRECTORY:directory,SEMIO_HOST_CAPACITY_TOTAL_MEGABYTES:"4096",SEMIO_LANGUAGE:"en"},sealedPolicyV1.promotion.verify.stageMegabytes,async(_environment:unknown,admitted?:string)=>{mode=admitted;},ports);
 expect([asked,mode]).toEqual([[2048,1024],"segmented"]);
});

test("a promotion admitted in the background publishes in the mode it was admitted in",async()=>{
 const root=fresh(),before=process.exitCode;let mode="";
 try{await startImplementationV1(root,["run","repo-mcp:install"],{SEMIO_REPO_INSTALL_SOURCE:"heal",SEMIO_LANGUAGE:"en"},{entry:"fixture",backgroundAdmission:async(environment,_megabytes,body)=>body(environment,"segmented"),promote:async(_root,_entry,_environment,_write,_stage,_generation,demand)=>{mode=(demand?.due as{mode?:()=>string}|undefined)?.mode?.()??"";return{status:"blocked",pointer:{digest:"a".repeat(64)}};}});}finally{process.exitCode=before??0;}
 expect(mode).toBe("segmented");
});

test("a verified promotion in sections reads every entry in its own generation",async()=>{
 for(const segmented of[true,false]){
  const generations=new Set<unknown>();
  await promoteVerifiedV1({root:fresh(),door:"door",kernels:["one","two"],argv:[],environment:{SEMIO_LANGUAGE:"en",SEMIO_HOST_CAPACITY_GRANT:"held"},say:()=>{},segmented:()=>segmented,stage:async(_entry,generation)=>{generations.add(generation);return{status:"fresh",pointer:{digest:"a".repeat(64)}};},commit:async(_entry,staged)=>staged,discard:()=>{}});
  expect(generations.size).toBe(segmented?3:1);
 }
});

const patternOf=(value:unknown):string|undefined=>typeof value!=="object"||value===null?undefined:"deferredPattern"in value&&typeof value.deferredPattern==="string"?value.deferredPattern:Object.values(value).map(patternOf).find(found=>found!==undefined);
const refusal=async(run:Promise<unknown>):Promise<unknown>=>run.then(()=>undefined,(error:unknown)=>error);

test("every path that gives up for memory says it in the sentence the checkout worker reads, with its seconds",async()=>{
 const pattern=new RegExp(patternOf(serves)!,"u"),refusals:unknown[]=[];
 for(const[path,completed]of[["grown",[]],["grown",[1900]],["direct",[]],["direct",[1900]]]as const){
  const directory=fresh();
  for(const peak of completed)await teach(directory,PUBLICATION,peak,Date.now());
  refusals.push(await refusal(renew(directory,path,gate(500))));
 }
 for(const upgrade of[async(signal:AbortSignal)=>until(signal),async()=>"held"]){
  const directory=fresh();
  refusals.push(await refusal(withSealedPromotionCapacityV1({SEMIO_HOST_CAPACITY_GRANT:"parent",SEMIO_HOST_CAPACITY_DIRECTORY:directory},()=>{},undefined,async()=>{},{rules,size,read:(()=>({id:"parent",cpu:1,jobs:1,reservedMegabytes:256})) as never,declare:()=>true,upgrade:upgrade as never})));
 }
 const directory=fresh();
 refusals.push(await refusal((withBackgroundPromotionCapacityV1 as (...args:unknown[])=>Promise<unknown>)({SEMIO_HOST_CAPACITY_DIRECTORY:directory,SEMIO_HOST_CAPACITY_TOTAL_MEGABYTES:"4096",SEMIO_LANGUAGE:"en"},sealedPolicyV1.promotion.verify.stageMegabytes,async()=>{},{size,guard:async()=>undefined,admit:async()=>{throw Object.assign(Error("not admitted"),{code:HOST_CAPACITY_NOT_ADMITTED_CODE_V1});}})));
 expect(refusals).toHaveLength(7);
 for(const error of refusals)for(const language of["en","de"]as const){
  const line=sealedErrorTextV1(error,[language]).replace(/\s+/gu," ").slice(0,200);
  expect((error as{code?:string}).code,line).toBe("SEMIO_PUBLICATION_DEFERRED");
  expect(Number(pattern.exec(line)?.[1]),line).toBeGreaterThanOrEqual(0);
 }
},60_000);
