import {test,expect} from "bun:test";
import {checkoutStageNameV1,checkoutStageAbandonedV1} from "../🟦️.ts";

test("stage cleanup proves owner absence in the same Linux PID namespace",()=>{
 const tagged=checkoutStageNameV1(514,"abcdef12","4026532000","linux");
 expect(tagged).toBe(".t514-abcdef12-n4026532000");
 for(const row of [
  {platform:"linux",ns:"4026532000",state:"absent",remove:true},
  {platform:"linux",ns:"4026532000",state:"present",remove:false},
  {platform:"linux",ns:"4026532000",state:"unknown",remove:false},
  {platform:"linux",ns:"4026532001",state:"absent",remove:false},
  {platform:"linux",ns:undefined,state:"absent",remove:false},
 ] as const)expect(checkoutStageAbandonedV1(tagged,row.platform,row.ns,()=>row.state)).toBe(row.remove);
 expect(checkoutStageAbandonedV1(".t514-abcdef12","linux","4026532000",()=>"absent")).toBe(false);
 expect(checkoutStageAbandonedV1(".t514-abcdef12","darwin",undefined,()=>"absent")).toBe(true);
 expect(checkoutStageAbandonedV1(".t514-abcdef12","darwin",undefined,()=>"present")).toBe(false);
 expect(checkoutStageAbandonedV1(".t514-dead","linux","4026532000",()=>"absent")).toBe(false);
});

test("both pruners keep foreign and untagged Linux stages while reclaiming proven dead stages",async()=>{
 const {mkdtempSync,mkdirSync,readdirSync,rmSync}=await import("node:fs"),{tmpdir}=await import("node:os"),{join}=await import("node:path"),api=await import("../🟦️.ts");
 const temp=mkdtempSync(join(tmpdir(),"stage-namespace-")),workspace=join(temp,"workspace"),env={SEMIO_LAND_CACHE:join(temp,"cache")},base=api.checkoutSnapshotBaseV1(workspace,env),ns=api.checkoutPidNamespaceV1(),dead=2147483646;
 try{
  mkdirSync(workspace);for(const route of ["explicit","retention"]){
   const same=api.checkoutStageNameV1(dead,"abcdef12",ns,process.platform),live=api.checkoutStageNameV1(process.pid,"abcdef13",ns,process.platform),foreign=api.checkoutStageNameV1(dead,"abcdef14",ns==="1"?"2":"1","linux"),legacy=`.t${dead}-abcdef15`;
   for(const name of new Set([same,live,foreign,legacy]))mkdirSync(join(base,name),{recursive:true});
   if(route==="explicit")await api.pruneAbandonedCheckoutStagesV1(workspace,env,()=>true);else await api.pruneCheckoutSnapshotsV1({workspace,environment:env,minimumFreeBytes:0});
   const left=readdirSync(base);expect(left).toContain(live);
   if(process.platform==="linux"){expect(left).toContain(foreign);expect(left).toContain(legacy);if(ns)expect(left).not.toContain(same);else expect(left).toContain(same);}else{expect(left).not.toContain(legacy);expect(left).toContain(foreign);}
   for(const name of left)rmSync(join(base,name),{recursive:true,force:true});
  }
 }finally{rmSync(temp,{recursive:true,force:true});}
});
