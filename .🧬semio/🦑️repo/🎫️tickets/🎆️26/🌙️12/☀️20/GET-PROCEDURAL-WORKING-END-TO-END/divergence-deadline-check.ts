// Runs the cases of 🧭️replica/🧪️tests/observation-deadline.test.ts without the suite runner (which needs a tool this host lacks).
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {join,resolve} from "node:path";
import ts from "typescript";
const root=resolve(import.meta.dir,"../../../../../../..");
const base=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🧭️replica");
const observation=JSON.parse(readFileSync(join(base,"🧬️schema/🔣️.json"),"utf8"));
const cases=JSON.parse(readFileSync(join(base,"🧪️tests/observation-deadline.json"),"utf8"));
const source=ts.createSourceFile("replica.ts",readFileSync(join(base,"🟦️.ts"),"utf8"),ts.ScriptTarget.Latest,true);
const owners=["CheckoutReplicaObservationErrorV1","fleetCheckoutReplicaV1"].map(name=>{
 const statement=source.statements.find(value=>(ts.isClassDeclaration(value)||ts.isFunctionDeclaration(value))&&value.name?.text===name)!;
 return statement.getText(source).replace(/^export /u,"");
});
const code=ts.transpileModule(owners.join("\n")+";return fleetCheckoutReplicaV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
let failed=0;
for(const row of cases){
 const started:string[]=[],completed:string[]=[],millis=73,report=29,store="/fleet",executable="/reader";
 const take=async<T>(name:string,value:T):Promise<T>=>{started.push(name);if(row.hang.includes(name))return new Promise(()=>{});completed.push(name);return value;};
 const runBoundedOffloadPhaseV1=async(work:(signal:AbortSignal)=>Promise<unknown>,options:{milliseconds:number})=>{
  if(options.milliseconds===report){
   if(row.hang.includes("divergence")){started.push("divergence");return{kind:"timeout"};}
   return{kind:"done",value:await work(new AbortController().signal)};
  }
  const controller=new AbortController();
  const running=work(controller.signal).then(value=>({value}),()=>undefined);
  await new Promise<void>(done=>setImmediate(done));
  if(row.pending.length===0){const settled=await Promise.race([running,new Promise<undefined>(done=>setImmediate(()=>done(undefined)))]);if(settled)return{kind:"done",value:settled.value};}
  controller.abort();
  return{kind:"timeout"};
 };
 const ports={observation,runBoundedOffloadPhaseV1,readFleetMachineV1:()=>({storeRoot:store,originId:"self"}),storeGateV1:{settle:()=>take("store",undefined),skip:()=>undefined},readAttestationV1:()=>take("attestation",{platform:"macos"}),readNamedReadyWorkerV1:()=>take("reader",{origin:"peer"}),fleetManifestDivergedOriginsV1:()=>take("divergence",new Set()),checkoutPeerEligibilityV1:()=>({eligible:true}),checkoutReadyPlatformV1:()=>true,CHECKOUT_TEST_POLICY_V1:{wait:{replicaMilliseconds:millis,divergenceMilliseconds:report}}};
 const view=new Function(...Object.keys(ports),code)(...Object.values(ports))("/checkout",()=>0,executable,()=>take("scheduler",undefined));
 try{
  const failure=await view.peers(undefined,undefined,"peer").then(()=>undefined,(error:unknown)=>error) as any;
  assert.deepEqual(started,row.started);
  assert.deepEqual(started.filter(name=>!completed.includes(name)),[...row.pending,...row.abandoned??[]]);
  if(row.pending.length===0)assert.equal(failure,undefined);
  else for(const language of ["en","de"]){
   const text=observation.messages[language];
   assert.equal(failure?.[language],text.deadline.replace("{milliseconds}",String(millis)).replace("{sources}",()=>row.pending.map((name:string)=>text.sources[name].replace("{path}",()=>name==="reader"?executable:store)).join(", ")));
  }
  console.log("ok  ",row.name);
 }catch(error){failed++;console.log("FAIL",row.name,String((error as Error).message).slice(0,300));}
}
console.log(cases.length-failed,"passed",failed,"failed");
process.exit(failed?1:0);
