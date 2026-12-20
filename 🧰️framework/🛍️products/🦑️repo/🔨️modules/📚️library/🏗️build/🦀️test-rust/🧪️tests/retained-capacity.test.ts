import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {requireLiveCompilerCapacityScopeV1,withCompilerCapacityScopeV1,type CompilerCapacityFactsV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🎟️capacity/🪆️scope/🟦️.ts";
import {declareBuildTestEnvelopeV1,withBuildTestInvocationV1} from "../../../../../../../🔨️modules/🏃️process/🧪️testing/📥️invocation/🟦️.ts";
import {scriptCompilerAdmissionControlV1,type CompilerAdmissionControl} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🎟️capacity/🎫️lease/🟦️.ts";
import {readRetainedRustExecutionAuthorityV1} from "../📸️retained/🧾️receipt/💾️authority.ts";
import fixture from "./retained-capacity.json" with {type:"json"};

declareBuildTestEnvelopeV1({owner:"test:retained-rust-capacity",maximumElapsedMilliseconds:30_000,capabilities:{}});

test("retained execution can read only the currently issued compiler capacity scope",()=>withBuildTestInvocationV1(async invocation=>{
 const directory=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"retained-capacity-")),control=scriptCompilerAdmissionControlV1(invocation,"test:retained-rust-capacity",10_000),sql=new Database(":memory:");
 const request={kind:"exact",parallelism:1} as const,results=new Map<string,boolean>();
 let escaped:(()=>void)|undefined;
 const observe=(id:string,facts:CompilerCapacityFactsV1,phase:CompilerAdmissionControl)=>{
  try{requireLiveCompilerCapacityScopeV1(facts,phase);results.set(id,true);}catch{results.set(id,false);}
 };
 try{
  await withCompilerCapacityScopeV1({directory,control,environment:{},request},async(facts,phase)=>{
   const identity=requireLiveCompilerCapacityScopeV1(facts,phase);
   expect(identity.id).toMatch(/^[a-f0-9]{32}$/u);
   expect(identity.parallelism).toBe(1);
   expect(requireLiveCompilerCapacityScopeV1(facts,phase)).toBe(identity);
   for(const row of fixture){
    if(row.context==="same")observe(row.id,row.facts==="copied"?{...facts}:facts,row.control==="copied"?{...phase}:phase);
    if(row.context==="closed")escaped=()=>observe(row.id,facts,phase);
   }
   await withCompilerCapacityScopeV1({directory,control:phase,environment:{},request},async(child,actual)=>{
    expect(requireLiveCompilerCapacityScopeV1(child,actual).id).not.toBe(identity.id);
    for(const row of fixture.filter(row=>row.context==="child"))observe(row.id,facts,actual);
   });
   await expect(readRetainedRustExecutionAuthorityV1({workspace:directory,invocation,control:phase,base:{} as never,lane:{} as never,facts})).rejects.toThrow();
  });
  escaped?.();
  const decision=sql.query("select (?1='same' and ?2='issued' and ?3='issued') as accepted");
  for(const row of fixture){
   expect(decision.get(row.context,row.facts,row.control),row.id).toEqual({accepted:Number(row.result)});
   expect(results.get(row.id),row.id).toBe(row.result);
  }
 }finally{sql.close();rmSync(directory,{recursive:true,force:true});}
}));
