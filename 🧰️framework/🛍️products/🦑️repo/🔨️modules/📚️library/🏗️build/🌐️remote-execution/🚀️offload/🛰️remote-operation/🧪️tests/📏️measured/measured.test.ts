/** 📏️ Contract: `test-file` is budgeted by the measured peak of each file it is asked for (the peaks the checkout tests record), else by its row of the file budget table, else by the class of a test file; placement, ranking and the worker's headroom check share that one number.
 * @see ../../📏️measured/🟦️.ts, ../../📐️policy/🟦️.ts */
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import {expect,test} from "bun:test";
import {CHECKOUT_TEST_POLICY_V1,checkoutTestPeakKeyV1} from "../../../🔬️checkout-test/📐️policy/🟦️.ts";
import {writeUnitPeakV1} from "../../../🚦️admission/🟦️.ts";
import {remoteExecutionNeedMegabytesV1} from "../../../../🌡️load/🧮️need/🟦️.ts";
import {remoteBudgetV1,remoteMeasuredMemoryMegabytesV1,remoteOperationTableV1} from "../../📐️policy/🟦️.ts";
import {snapshotPreparationMegabytesV1} from "../../../../../📸️snapshot/🪶️preparation/🟦️.ts";
import {readTestFileBudgetsV1} from "../../../../../../../../../../🔨️modules/🏃️process/🧪️testing/👷️workers/📏️file-budgets/🟦️.ts";
import {remoteMeasuredPathV1,remoteMeasuredPeakV1,remoteMeasuredRecordV1,remoteRequestMemoryMegabytesV1} from "../../📏️measured/🟦️.ts";
import {runRemoteOperationV1} from "../../🔌️client/🟦️.ts";
import {remoteRunArgumentsV1} from "../../⌨️command/🟦️.ts";
import {machinePathV1} from "../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {checkoutTestMemoRootV1} from "../../../🔬️checkout-test/🔌️client/🟦️.ts";
import vectors from "./measured.json" with {type:"json"};

const row=remoteOperationTableV1().get("test-file")!,rules=CHECKOUT_TEST_POLICY_V1.measured;

test("the catalogue declares the default and measures test-file by its paths",()=>{
 expect(row.spec.measuredBy).toBe("paths");
 expect(row.spec.memoryMegabytes).toBe(vectors.default);
 expect(remoteExecutionNeedMegabytesV1("test-file")).toBe(vectors.class);
 expect(remoteOperationTableV1().get("leases status")!.spec.measuredBy).toBeUndefined();
});

test("every shared case gives the need of the third-party oracle",()=>{
 const done=spawnSync("python3",["-I",fileURLToPath(new URL("./measured.py",import.meta.url)),fileURLToPath(new URL("./measured.json",import.meta.url)),String(rules.marginBasisPoints),String(rules.minimumMegabytes),String(rules.maximumMegabytes)],{encoding:"utf8"});
 expect(done.status,done.stderr).toBe(0);
 const oracle=JSON.parse(done.stdout) as number[];
 vectors.cases.forEach((item,index)=>{
  const peaks=item.peaks as Record<string,number>,rows=("declared" in item?item.declared:{}) as Record<string,number>,got=remoteMeasuredMemoryMegabytesV1(row,item.paths,path=>peaks[path],path=>rows[path]);
  expect(got,item.name).toBe(item.expected);
  expect(oracle[index],item.name+" oracle").toBe(item.expected);
 });
});

test("placement, ranking and the worker's headroom check share one budget",()=>{
 const need=remoteMeasuredMemoryMegabytesV1(row,["a.ts"],()=>1000);
 expect(need).toBe(1150);
 const client=remoteBudgetV1(row,{seconds:60,memoryMegabytes:need}),worker=remoteBudgetV1(row,{seconds:60,memoryMegabytes:client.memoryMegabytes});
 expect(client.memoryMegabytes).toBe(1150);
 expect(worker.memoryMegabytes).toBe(client.memoryMegabytes);
 expect(remoteBudgetV1(row,{seconds:60,memoryMegabytes:1}).memoryMegabytes).toBe(Math.max(snapshotPreparationMegabytesV1,Math.min(row.spec.memoryMegabytes,rules.minimumMegabytes)));
 const flat=remoteOperationTableV1().get("leases status")!;
 expect(remoteBudgetV1(flat,{seconds:60,memoryMegabytes:1}).memoryMegabytes).toBe(flat.spec.memoryMegabytes);
 expect(remoteMeasuredMemoryMegabytesV1(flat,["a.ts"],()=>100)).toBe(flat.spec.memoryMegabytes);
});

test("the request reads the peaks the checkout tests recorded, by the workspace-relative path",()=>{
 const root=mkdtempSync(join(tmpdir(),"measured-"));
 try{
  const store=machinePathV1(checkoutTestMemoRootV1(root),".cache","f",rules.directory);
  writeUnitPeakV1(store,checkoutTestPeakKeyV1("test-file","x/a.test.ts"),1000,1);
  expect(remoteMeasuredPeakV1(root,"x/a.test.ts")).toBe(1000);
  expect(remoteMeasuredPeakV1(root,join(root,"x","a.test.ts"))).toBe(1000);
  expect(remoteMeasuredPeakV1(root,"x/b.test.ts")).toBeUndefined();
  expect(remoteMeasuredPathV1(root,join(root,"x","a.test.ts"))).toBe("x/a.test.ts");
  expect(remoteRequestMemoryMegabytesV1(root,row,{paths:["x/a.test.ts"]})).toBe(1150);
  expect(remoteRunArgumentsV1(["run","--on=any","test-file","x/a.test.ts"])).toMatchObject({arguments:{paths:["x/a.test.ts"]},target:{kind:"any",capability:row.spec.capability}});
  expect(remoteRunArgumentsV1(["run","--on=any","--memory=1400","--headroom=1600","test-file","x/a.test.ts"])).toMatchObject({memoryMegabytes:1400,target:{headroomMegabytes:1600}});
  expect(remoteRequestMemoryMegabytesV1(root,row,{paths:["x/a.test.ts","x/b.test.ts"]})).toBe(vectors.class);
  expect(remoteRequestMemoryMegabytesV1(root,row,{})).toBe(row.spec.memoryMegabytes);
  for(const file of readTestFileBudgetsV1().files)expect(remoteRequestMemoryMegabytesV1(root,row,{paths:[file.path]}),file.path).toBe(file.megabytes);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a fleet-placed test-file run records the worker's measured peak of its one file into the shared store, bounded and learned like a checkout test",()=>{
 const root=mkdtempSync(join(tmpdir(),"measured-"));
 try{
  const base={root,memoRoot:checkoutTestMemoRootV1(root),id:"test-file",arguments:{paths:["x/a.test.ts"]},exitCode:0};
  expect(remoteMeasuredPeakV1(root,"x/a.test.ts")).toBeUndefined();
  expect(remoteMeasuredRecordV1({...base,peakMegabytes:1000})).toBe(true);
  expect(remoteMeasuredPeakV1(root,"x/a.test.ts")).toBe(1000);
  expect(remoteRequestMemoryMegabytesV1(root,row,{paths:["x/a.test.ts"]})).toBe(1150);
  expect(remoteMeasuredRecordV1({...base,exitCode:1,peakMegabytes:600})).toBe(true);
  expect(remoteMeasuredPeakV1(root,"x/a.test.ts")).toBeLessThan(1000);
  expect(remoteRequestMemoryMegabytesV1(root,row,{paths:["x/a.test.ts"]})).toBeGreaterThanOrEqual(rules.minimumMegabytes);
  expect(remoteMeasuredRecordV1({...base,peakMegabytes:99999})).toBe(true);
  expect(remoteRequestMemoryMegabytesV1(root,row,{paths:["x/a.test.ts"]})).toBeLessThanOrEqual(rules.maximumMegabytes);
  expect(remoteMeasuredRecordV1({...base,arguments:{paths:["x/a.test.ts","x/b.test.ts"]},peakMegabytes:900})).toBe(false);
  expect(remoteMeasuredRecordV1({...base,id:"typecheck",peakMegabytes:900})).toBe(false);
  expect(remoteMeasuredRecordV1({...base,exitCode:137,peakMegabytes:900})).toBe(false);
  expect(remoteMeasuredRecordV1({...base,arguments:{paths:["x/c.test.ts"]}})).toBe(false);
  expect(remoteMeasuredPeakV1(root,"x/b.test.ts")).toBeUndefined();
  expect(remoteMeasuredPeakV1(root,"x/c.test.ts")).toBeUndefined();
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("repo fleet run test-file through a worker writes the peak the worker reported, so a file never offloaded converges",async()=>{
 const root=mkdtempSync(join(tmpdir(),"measured-"));
 try{
  const result={version:1,kind:"operation",origin:"g1-m04",operation:"test-file",status:"done",exitCode:0,seconds:1,tail:{stdout:"",stderr:""}};
  const memory={readActionResult:async()=>undefined} as never,release=async()=>{};
  const ask=async(peakMegabytes:number|undefined,file:string)=>runRemoteOperationV1({root,memoRoot:checkoutTestMemoRootV1(root),environment:{},id:"test-file",arguments:{paths:[file]},target:{kind:"worker",name:"g1-m04"},platform:"linux-x64",budget:{seconds:60,memoryMegabytes:3072},language:"en",ports:{
   replica:{origin:"requester",cut:async()=>({}),namedSetup:async()=>({ready:true,detail:"ready"}),digest:()=>"d"} as never,
   openSession:async()=>({endpoint:"http://x",content:memory,instance:"main",token:undefined,executionToken:undefined,workspace:undefined}),
   ship:(async()=>({digest:{hash:"a".repeat(64),size_bytes:1},release})) as never,
   execute:(async()=>({kind:"done",actionResult:{},cached:false,origin:"g1-m04"})) as never,
   read:(async()=>({directory:new Map(),files:new Map(),stdout:Buffer.from(JSON.stringify(result)),stderr:Buffer.alloc(0),exitCode:0,...peakMegabytes===undefined?{}:{peakMegabytes}})) as never,
   sleep:async()=>{}}} as never);
  const done=await ask(2000,"x/never-offloaded.test.ts");
  expect(done.kind).toBe("done");
  expect(remoteMeasuredPeakV1(root,"x/never-offloaded.test.ts")).toBe(2000);
  expect(remoteRequestMemoryMegabytesV1(root,row,{paths:["x/never-offloaded.test.ts"]})).toBe(2300);
  await ask(undefined,"x/unmeasured.test.ts");
  expect(remoteMeasuredPeakV1(root,"x/unmeasured.test.ts")).toBeUndefined();
 }finally{rmSync(root,{recursive:true,force:true});}
});
