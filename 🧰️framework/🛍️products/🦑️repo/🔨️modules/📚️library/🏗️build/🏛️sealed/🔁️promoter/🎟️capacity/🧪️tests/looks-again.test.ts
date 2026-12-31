/** 🔁️ Contract: of two renewals that wait on one machine for the same tools, the second looks again once it gets its turn: what the first one published is not captured again, and while its own check still waited it never takes the memory of a publication. An independent Python model judges the same vectors.
 * @see ../🟦️.ts
 * @see ../../../📤️promotion/🟦️.ts `resolveSealedImplementationV1` */
import{afterAll,expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{mkdtempSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{fileURLToPath}from"node:url";
import{sealedEntryOfV1}from"../../../🟦️.ts";
import{commitStagedSealedV1,discardStagedSealedV1,resolveSealedImplementationV1}from"../../../📤️promotion/🟦️.ts";
import{startImplementationV1,type TrampolineOptionsV1}from"../../../🚦️trampoline/🟦️.ts";
import{fixtureCaptureV1,fixtureEntryV1,fixtureLoaderV1,makeFixtureWorkspaceV1,testPolicyV1}from"../../../🧪️tests/🧫️fixtures/🟦️.ts";
import{withSealedPromotionCapacityV1}from"../🟦️.ts";
import table from"./looks-again.json"with{type:"json"};

const here=dirname(fileURLToPath(import.meta.url)),oracle=JSON.parse(spawnSync("python3",["-I",join(here,"looks-again.py"),here],{encoding:"utf8"}).stdout) as{asked:number[];captured:number}[];
const roots:string[]=[],kept=(root:string)=>{roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const signalled=()=>{let done!:()=>void;const wait=new Promise<void>(next=>{done=next;});return{wait,done};};

/** 🚪️ A gate whose turns the test hands out: every reservation and every growth is noted and held until it is opened. */
function gate(){
 const turns:Readonly<{who:string;megabytes:number;open:()=>void}>[]=[],grants=new Map<string,{reserved:number;wanted:number;who:string}>(),waiting=new Set<()=>void>();let next=0;
 const turn=(who:string,megabytes:number)=>{const held=signalled();turns.push({who,megabytes,open:held.done});for(const wake of waiting)wake();return held.wait;};
 return{turns,
  asked:(who:string)=>turns.filter(row=>row.who===who).map(row=>row.megabytes),
  arrived:async(who:string,count:number)=>{while(turns.filter(row=>row.who===who).length<count)await new Promise<void>(next=>{const wake=()=>{waiting.delete(wake);next();};waiting.add(wake);});return turns.filter(row=>row.who===who)[count-1]!;},
  ports:(who:string)=>({
   size:()=>({megabytes:table.publicationMegabytes,segmentMegabytes:table.publicationMegabytes,capMegabytes:table.publicationMegabytes,basis:"flat" as const}),check:()=>table.checkMegabytes,guard:async()=>undefined,declare:()=>true,
   read:((environment:Record<string,string|undefined>)=>{const id=environment.SEMIO_HOST_CAPACITY_GRANT,grant=id===undefined?undefined:grants.get(id);return grant?{id:id!,jobs:1,cpu:1,reservedMegabytes:grant.reserved,retainReservation:true}:undefined;}) as never,
   reserve:((input:{megabytes?:number;quietMegabytes?:number})=>{const id="g"+ ++next,megabytes=input.quietMegabytes??input.megabytes!;grants.set(id,{reserved:megabytes,wanted:input.megabytes!,who});return{granted:turn(who,megabytes).then(()=>({jobs:1,megabytes:input.megabytes!,environment:{SEMIO_HOST_CAPACITY_GRANT:id}})),release:()=>{grants.delete(id);},ended:async()=>{}};}) as never,
   upgrade:(async(_signal:unknown,environment:Record<string,string|undefined>)=>{const grant=grants.get(environment.SEMIO_HOST_CAPACITY_GRANT!)!;await turn(grant.who,grant.wanted);grant.reserved=grant.wanted;return"upgraded";}) as never,
  }),
 };
}

function renewal(run:string,root:string,directory:string,host:ReturnType<typeof gate>,who:string,captured:()=>void):Promise<void>{
 const environment={SEMIO_HOST_CAPACITY_DIRECTORY:directory},resolve=(path:string,admitted:NodeJS.ProcessEnv,extra:Readonly<Record<string,unknown>>)=>resolveSealedImplementationV1(root,sealedEntryOfV1(root,path,testPolicyV1),{policy:testPolicyV1,capture:fixtureCaptureV1(root,path,captured),loader:fixtureLoaderV1,environment:admitted,write:()=>{},...extra});
 if(run==="start")return withSealedPromotionCapacityV1(environment,()=>{},undefined,async(admitted,signal,due)=>{await resolve(fixtureEntryV1,admitted,{signal,due});},{phased:true,...host.ports(who)});
 const options:TrampolineOptionsV1={entry:fixtureEntryV1,policy:testPolicyV1,
  promotionCapacity:(admission,write,signal,work,ports)=>withSealedPromotionCapacityV1(admission,write,signal,work,{...ports,...host.ports(who)}),
  promote:(_root,path,admitted,_write,stage,_generation,demand)=>resolve(path,admitted,{stage,current:demand?.current,signal:demand?.signal,...demand?.due?{due:demand.due}:{}}),
  commit:(_root,path,staged,admitted,write,tested,signal)=>commitStagedSealedV1(root,sealedEntryOfV1(root,path,testPolicyV1),staged,{policy:testPolicyV1,environment:admitted,write,tested,signal}),
  discard:(_root,path,staged)=>discardStagedSealedV1(sealedEntryOfV1(root,path,testPolicyV1),staged)};
 return startImplementationV1(root,["repo","test-file"],{...environment,SEMIO_REPO_SEAL:"promote"},options);
}

test.each(table.cases.map((row,index)=>({...row,index})))("$name",async row=>{
 const root=kept(makeFixtureWorkspaceV1()),directory=kept(mkdtempSync(join(tmpdir(),"looks-again-"))),host=gate(),exit=process.exitCode;let captured=0;
 try{
  const first=renewal(row.run,root,directory,host,"first",()=>{captured++;});(await host.arrived("first",1)).open();
  const orEnd=<V>(turn:Promise<V>,run:Promise<void>)=>Promise.race([turn,run.then(()=>undefined)]),growth=await orEnd(host.arrived("first",2),first);
  const second=renewal(row.run,root,directory,host,"second",()=>{captured++;}),check=await host.arrived("second",1);
  if(row.waits==="growth"){check.open();const wanted=await orEnd(host.arrived("second",2),second);growth?.open();await first;wanted?.open();}
  else{growth?.open();await first;check.open();}
  await second;
  expect(oracle[row.index]).toEqual({asked:row.asked,captured:row.captured});
  expect(host.asked("second")).toEqual(row.asked);
  expect(captured).toBe(row.captured);
 }finally{process.exitCode=exit??0;}
},60_000);
