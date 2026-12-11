/** 🐘️ Contract: when the closure frontier names several owners known to be giants, discovery requests up to the giant limit of them at once instead of one after another, and the admission is the same as without the giant look-ahead.
 * @see ../../🟦️.ts */
import {expect,test} from "bun:test";
import {buildInvocationGraphSelectionV1,closeBuildOwnerAdmissionV1,readBuildOwnerRegistryV1} from "../../🟦️.ts";
const names=["a","g1","b","g2","c","g3","g4","d"],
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
