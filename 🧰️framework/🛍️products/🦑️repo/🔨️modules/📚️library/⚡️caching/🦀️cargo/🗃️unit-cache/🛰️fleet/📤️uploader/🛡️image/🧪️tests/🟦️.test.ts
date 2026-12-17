import {expect,test} from "bun:test";
import {sameRustUnitImageV1,withRustUnitImageSharedReadV1} from "../🟦️.ts";
import rows from "./🔣️.json" with {type:"json"};
test("mounted publication identity follows neutral vectors",()=>{for(const row of rows)expect(sameRustUnitImageV1(row.a,row.b)).toBe(row.expected);});
test("missing original checkout and lease namespace pauses before body",async()=>{let entered=false;const result=await withRustUnitImageSharedReadV1({workspace:"/semio-missing-custody-checkout",signal:new AbortController().signal},async()=>{entered=true;return 1;});expect(result.status).toBe("paused");expect(entered).toBe(false);});

test("managed sweep pauses without inspecting an unadmitted root",async()=>{const {withSpoolSweepCustodyV1}=await import("../../../../../../../🏗️build/🌐️remote-execution/🛰️sidecar/📮️spool/🟦️.ts");let calls=0;const result=await withSpoolSweepCustodyV1(async()=>({status:"paused"}),async()=>{calls++;return 1;});expect(result.status).toBe("paused");expect(calls).toBe(0);});

test("cancelled admission retains the exact registered Rust root",async()=>{
 if(process.platform!=="darwin")return;
 const {tmpdir}=await import("node:os"),base=process.env.SEMIO_TEST_ARTIFACT_DIR||tmpdir();
 const {mkdtempSync,rmSync}=await import("node:fs"),{join}=await import("node:path"),{registerSpoolV1,readSpoolRegistryV1}=await import("../../../📮️registry/🟦️.ts"),{repositoryCacheBudgetV1}=await import("../../../../../../💾️storage/🔒️enforcement/📦️budget/🟦️.ts"),{sweepSpoolsV1}=await import("../../../../../../../🏗️build/🌐️remote-execution/🛰️sidecar/📮️spool/🟦️.ts");
 const cas=mkdtempSync(join(base,"spool-")),workspace=cas,environment={SEMIO_CAS_ROOT:cas},root=join(repositoryCacheBudgetV1(workspace).partitions.rust.directory,"m","u"),stop=new AbortController();
 try{registerSpoolV1(root,environment,"test");stop.abort();const result=await sweepSpoolsV1(environment,false,{workspace,signal:stop.signal});expect(result.skipped).toBe(1);expect(result.forgotten).toBe(0);expect(readSpoolRegistryV1(environment).length).toBe(1);}finally{rmSync(cas,{recursive:true,force:true});}
});
