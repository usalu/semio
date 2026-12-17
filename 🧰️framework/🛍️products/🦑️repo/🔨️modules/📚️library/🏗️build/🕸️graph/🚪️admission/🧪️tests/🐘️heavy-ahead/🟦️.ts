/** 🐘️ Contract: when the closure frontier names several owners known to be giants, discovery requests up to the giant limit of them at once instead of one after another, and the admission is the same as without the giant look-ahead.
 * @see ../../🟦️.ts */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {buildInvocationGraphSelectionV1,closeBuildOwnerAdmissionV1,readBuildOwnerRegistryV1} from "../../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};
const names=fixture.owners,
 registry=readBuildOwnerRegistryV1({version:1,owners:names.map((name,index)=>({name,root:"owner"+index,manifest:"owner"+index+"/📋️project.json",packages:[]})),catalogProviders:[]}),
 selection=buildInvocationGraphSelectionV1(["run-many","-t","component","-p",names.join(",")]);
const run=async(heavy:boolean)=>{
 let live=0,peakGiants=0;const order:string[]=[];
 const inspect=async(owner:{name:string;manifest:string})=>{
  order.push(owner.name);const giant=owner.name.startsWith("g");
  if(giant){live++;peakGiants=Math.max(peakGiants,live);await new Promise(resolve=>setTimeout(resolve,30));live--;}
  return {project:{name:owner.name,targets:{component:{}}},files:[owner.manifest],dependencies:[]};
 };
 const closed=await closeBuildOwnerAdmissionV1(selection,registry,inspect as never,undefined,undefined,undefined,()=>2,undefined,undefined,heavy?{width:()=>3,is:request=>request.owner.name.startsWith("g")}:undefined);
 return {closed:JSON.stringify(closed),peakGiants,order};
};
test("known giants are discovered concurrently, at least the giant limit at once, and the admission is unchanged",async()=>{
 const serial=await run(false),ahead=await run(true);
 expect(ahead.peakGiants).toBeGreaterThanOrEqual(3);
 expect(serial.peakGiants).toBeLessThan(ahead.peakGiants);
 expect(ahead.closed).toBe(serial.closed);
});

test("a one-owner cut serializes ordinary and giant discovery",async()=>{
 const before=process.env.SEMIO_GRAPH_CUT_CONCURRENCY;
 process.env.SEMIO_GRAPH_CUT_CONCURRENCY=String(fixture.cut);
 try{
  const events:{owner:string;delta:number}[]=[];
  const closed=await closeBuildOwnerAdmissionV1(selection,registry,async owner=>{
   events.push({owner:owner.name,delta:1});await new Promise(resolve=>setTimeout(resolve,5));events.push({owner:owner.name,delta:-1});
   return {project:{name:owner.name,targets:{component:{}}},files:[owner.manifest],dependencies:[]};
  },undefined,undefined,undefined,()=>2,undefined,undefined,{width:()=>3,is:request=>request.owner.name.startsWith("g")});
  const oracle=new Database(":memory:");
  try{
   oracle.run("CREATE TABLE events (seq INTEGER PRIMARY KEY, owner TEXT NOT NULL, delta INTEGER NOT NULL)");
   const insert=oracle.prepare("INSERT INTO events (seq,owner,delta) VALUES (?,?,?)");
   events.forEach((event,index)=>insert.run(index,event.owner,event.delta));
   const row=oracle.query("SELECT MAX(active) AS peak FROM (SELECT SUM(delta) OVER (ORDER BY seq) AS active FROM events)").get() as {peak:number};
   const owners=oracle.query("SELECT DISTINCT owner FROM events WHERE delta=1 ORDER BY owner").all() as {owner:string}[];
   expect(row.peak).toBe(fixture.expectedPeak);
   expect(owners.map(row=>row.owner)).toEqual(fixture.expectedOwners);
   expect(closed.owners).toEqual(fixture.expectedOwners);
  }finally{oracle.close();}
 }finally{if(before===undefined)delete process.env.SEMIO_GRAPH_CUT_CONCURRENCY;else process.env.SEMIO_GRAPH_CUT_CONCURRENCY=before;}
});
