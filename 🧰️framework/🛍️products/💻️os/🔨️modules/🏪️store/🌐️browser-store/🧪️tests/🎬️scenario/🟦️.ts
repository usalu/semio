import {createBrowserStoreV1,projectBrowserLibraryV1,type BrowserEntryV1,type RecordStoreV1} from "../../🟦️.ts";
import {withBrowserCustodyV1} from "../../🔒️custody/🟦️.ts";
import {withActiveBrowserCustodyV1} from "../../🔒️custody/🧱️active/🟦️.ts";
import {recoverBrowserCustodyV1} from "../../🔒️custody/🧹️recovery/🟦️.ts";

export type ScenarioStep=Readonly<{do:string;id?:string;name?:string;copy?:string;text?:string;expected?:number|null;want?:unknown}>;

/** 🎬️ Runs the language-neutral steps on one record store and answers what each step observed. */
export async function runBrowserStoreScenarioV1(records:RecordStoreV1,steps:readonly ScenarioStep[],locks:Pick<LockManager,"request">=globalThis.navigator?.locks ?? {request:async(name:string,_options:unknown,run:(lock:unknown)=>Promise<unknown>)=>run({name,mode:"exclusive"})} as unknown as Pick<LockManager,"request">):Promise<readonly unknown[]>{
 let clock=0;
 const store=await createBrowserStoreV1(records,{now:()=>++clock}),observed:unknown[]=[];
 for(const step of steps){
  const id=step.id!;
  if(step.do==="create")await withBrowserCustodyV1(locks,id,async permit=>{const {generation}=await store.reserveCustody(id,permit);await store.createReserved(id,step.name!,"s.draw",undefined,generation,permit);});
  else if(step.do==="rename")await store.rename(id,step.name!);
  else if(step.do==="duplicate")await withBrowserCustodyV1(locks,step.copy!,async permit=>{const {generation}=await store.reserveCustody(step.copy!,permit);await store.duplicate(id,step.copy!,step.name!,{generation,permit,references:await store.references(id)});});
  else if(step.do==="remove")await store.remove(id);
  else if(step.do==="restore")await store.restore(id);
  else if(step.do==="purge")await withBrowserCustodyV1(locks,id,async permit=>{const current=await store.readCustody(id,permit);if(!current)throw Error("missing custody");await store.purgeReserved(id,{generation:current.generation,permit});await recoverBrowserCustodyV1(store,{acknowledge:async()=>({released:0,retained:0})},id,permit);});
  if(step.do==="write")observed.push(await withActiveBrowserCustodyV1(store,locks,id,({custody})=>store.write(id,new TextEncoder().encode(step.text!),step.expected!,{custody})));
  else if(step.do==="read"){const found=await store.read(id);observed.push(found&&{text:new TextDecoder().decode(found.bytes),revision:found.revision,recovered:found.recovered});}
  else if(step.do==="names"||step.do==="deleted")observed.push((await store.list({deleted:step.do==="deleted"})).map(entry=>entry.name));
  else if(step.do==="kinds")observed.push((await store.history()).map(event=>event.kind));
 }
 const replayed=new Map<string,BrowserEntryV1>();
 for(const event of await store.history()){const entry=projectBrowserLibraryV1(replayed.get(event.id),event);if(entry===undefined)replayed.delete(event.id);else replayed.set(event.id,entry);}
 const held=[...await store.list(),...await store.list({deleted:true})];
 observed.push({replayMatches:held.length===replayed.size&&held.every(entry=>replayed.get(entry.id)?.name===entry.name&&replayed.get(entry.id)?.deleted===entry.deleted)});
 return observed;
}
export const expectedBrowserStoreScenarioV1=(steps:readonly ScenarioStep[]):readonly unknown[]=>[...steps.filter(step=>"want" in step).map(step=>step.want),{replayMatches:true}];
