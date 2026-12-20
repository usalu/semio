import {expect,test} from "bun:test";
import Ajv from "ajv";
import {mkdtempSync,rmSync} from "node:fs";
import {join} from "node:path";
import {tmpdir} from "node:os";
import {remoteRunArgumentsV1} from "../⌨️command/🟦️.ts";
import {createRemoteOperationsV1} from "../👷️worker/🟦️.ts";
import vectors from "./cad-budget.json" with {type:"json"};
import remoteSchema from "../🧬️schema/🔣️.json" with {type:"json"};
import suite from "../../../../../../../../💻️os/🔨️modules/🧑‍💻dev/🗂️suites/🔣️.json" with {type:"json"};
import policy from "../../../../🔬️test-file/🔣️.json" with {type:"json"};
import {REMOTE_OPERATION_POLICY_V1,remoteBudgetV1,remoteOperationTableV1,resolveRemoteOperationV1} from "../📐️policy/🟦️.ts";

const paidRoot=vectors.cases.find(row=>row.name==="exact paid root and Window Kits")!;

test("only exact signed test scopes receive their funded receiver budgets",()=>{
 const schema={type:"object",required:["cases"],properties:{cases:{type:"array",minItems:5,items:{type:"object",required:["name","paths","json","requested","seconds"],properties:{name:{type:"string"},paths:{type:"array",minItems:1,items:{type:"string"}},json:{type:"boolean"},requested:{type:"integer",minimum:1},seconds:{type:"integer",minimum:1}}}}}};
 const ajv=new Ajv({strict:false});
 expect(ajv.validate(schema,vectors)).toBe(true);
 expect(ajv.validate({definitions:remoteSchema.definitions,$ref:"#/definitions/Policy"},REMOTE_OPERATION_POLICY_V1)).toBe(true);
 const expected=Math.ceil((suite.suites[0]!.preparationMs+suite.suites[0]!.budgetMs+policy.capacityWaitMs+policy.elapsedSlackMs)/1000);
 expect(expected).toBe(17220);
 const nativeSeconds=Math.ceil((policy.native.cargo.maximumFundedMs+policy.native.budgetMs+policy.capacityWaitMs+policy.elapsedSlackMs)/1000);
 expect(nativeSeconds).toBe(9120);
 expect(paidRoot.seconds).toBe(2*nativeSeconds);
 const cli=remoteRunArgumentsV1(["run","--on","g1-m04","--platform=linux-x64","--capability=test","--memory=3072","--seconds=17220","test-file","--json",vectors.cases[0]!.paths[0]!]);
 expect(cli).toMatchObject({id:"test-file",seconds:17220,arguments:{json:true,paths:vectors.cases[0]!.paths}});
 const nativeCli=remoteRunArgumentsV1(["run","--on","g1-m06","--platform=darwin-arm64","--capability=test","--memory=3072","--seconds="+paidRoot.requested,"test-file","--json",...paidRoot.paths]);
 expect(nativeCli).toMatchObject({id:"test-file",seconds:paidRoot.requested,arguments:{json:true,paths:paidRoot.paths}});
 const defaultNativeCli=remoteRunArgumentsV1(["run","--on","g1-m06","--platform=darwin-arm64","test-file","--json",...paidRoot.paths]);
 expect(defaultNativeCli.seconds).toBe(paidRoot.seconds);
 const shorterNativeCli=remoteRunArgumentsV1(["run","--on","g1-m06","--seconds=42","test-file","--json",...paidRoot.paths]);
 expect(shorterNativeCli.seconds).toBe(42);
 for(const row of vectors.cases.filter(row=>row.name.startsWith("exact Process"))){
  const cli=remoteRunArgumentsV1(["run","--on","any","--platform=linux-x64","test-file","--json",...row.paths]);
  expect(cli.seconds,row.name).toBe(nativeSeconds);
 }
 for(const row of vectors.cases){
  const resolved=resolveRemoteOperationV1(remoteOperationTableV1(),"test-file",{paths:row.paths,json:row.json});
  expect(resolved.ok,row.name).toBe(true);
  if(resolved.ok)expect(remoteBudgetV1(resolved.row,{seconds:row.requested,memoryMegabytes:3072}).seconds,row.name).toBe(row.seconds);
 }
 for(const plan of [vectors.cases[0]!,paidRoot]){
  const withBail=resolveRemoteOperationV1(remoteOperationTableV1(),"test-file",{paths:plan.paths,json:true,bail:true});
  expect(withBail.ok).toBe(true);
  if(withBail.ok)expect(remoteBudgetV1(withBail.row,{seconds:plan.requested,memoryMegabytes:3072}).seconds).toBe(1800);
 }
});


test.each([vectors.cases[0]!,paidRoot,...vectors.cases.filter(row=>row.name.startsWith("exact Process"))])("the receiver funds $name",async plan=>{
 const directory=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"semio-cad-budget-"));
 let budget=0;
 try{
  const cut={"g1-m01":{segment:2,bytes:50}};
  const replica={origin:"g1-m04",cut:async()=>cut,ready:async()=>({ready:true,detail:"ready"}),namedSetup:async()=>({ready:true,detail:"ready"}),digest:()=>"d"};
  const worker=createRemoteOperationsV1({root:"/checkout",repo:"/bin/repo",replica,environment:{},capabilities:["test"],available:async()=>10000,directory,waitMilliseconds:0,pollMilliseconds:5000,watch:(options)=>{const first=options.stages?.[0];if(first)budget=first.budgetMilliseconds;return {stage(){},beat(){},end(){}} as never;}});
  const request={version:1 as const,kind:"operation" as const,nonce:"1".repeat(32),operation:{id:"test-file",arguments:{json:true,paths:plan.paths}},target:{kind:"worker" as const,name:"g1-m04"},cut,language:"en" as const,budget:{seconds:plan.requested,memoryMegabytes:3072}};
  const begun=await worker.begin(request,new AbortController().signal);
  expect(begun.kind).toBe("run");
  if(begun.kind==="run"){expect(begun.argv).toEqual(["/bin/repo","test-file","--json","--",...plan.paths]);begun.onSpawn?.(12345);expect(budget).toBe(plan.seconds*1000);await begun.onEnd?.("ended");}
 }finally{rmSync(directory,{recursive:true,force:true});}
});
