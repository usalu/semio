import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {lstat,mkdir,mkdtemp,readdir,rm,writeFile} from "node:fs/promises";
import {join} from "node:path";
import {captureCheckoutSnapshotV1,checkoutSnapshotBaseV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {readIssuedScriptProcessEnvelopeV1,requireIssuedResourceControlInvocationV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {resolveDiskWatermarksV1} from "../../../../🏗️build/🌡️host-capacity/🧹️disk-watermark/🟦️.ts";
import {isProcessMatrixSourceDigestV1,isProcessMatrixWorkerReadinessV1,preflightProcessMatrixCaptureCompilerV1,processMatrixCaptureRequestV1,processMatrixSnapshotDiskGuardV1,publishProcessMatrixWorkerReadinessCommandV1,readProcessMatrixSourceDigestV1,withFreshProcessMatrixArgumentsV1} from "../🟦️.ts";
import {processMatrixSourceReserveMegabytesV1} from "../../🌱️birth/🟦️.ts";
import birthSchema from "../../🌱️birth/🧬️schema/🔣️.json" with {type:"json"};
import cases from "./disk.json";
import captureCases from "./capture-arguments.json";
import {readFileSync} from "node:fs";
import ts from "typescript";

const workspace="/process-matrix-fixture",base=workspace+"/snapshot",totalBytes=256*1024**3;
const sourceReserve=birthSchema.$defs.ProcessMatrixProtocol.const.sourceCaptureReserveMegabytes;
const {hardBytes}=resolveDiskWatermarksV1({platform:process.platform,totalBytes});

test("capture and digest observation both use the held portable dependency bindings",()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("matrix-source.ts",source,ts.ScriptTarget.Latest,true);
 const find=(name:string)=>{const node=tree.statements.find(row=>ts.isFunctionDeclaration(row)&&row.name?.text===name);if(!node)throw Error("Missing "+name);return node.getText(tree);};
 expect(find("withFreshProcessMatrixArgumentsV1")).toContain("capture=>withMatrixBindingsV1");
 expect(find("withFreshProcessMatrixArgumentsV1")).toContain("capture(bindings,control.signal)");
 expect(find("readProcessMatrixSourceDigestV1")).toContain("portableDependencyBindings:bindings");
 expect(find("withMatrixBindingsV1")).toContain("withJavascriptDependencyCaptureBindingsV1");
});
const facts=(partition:string,headroom:number|null)=>headroom===null?undefined:{partition,totalBytes,freeBytes:hardBytes+headroom};

test("the snapshot writer checks both volumes and in-flight bytes with an independent oracle",()=>{
  const budget={type:["integer","null"]};
  const schema={type:"array",items:{type:"object",additionalProperties:false,required:["workspace","snapshot","pending","accepted"],properties:{
    workspace:budget,snapshot:budget,pending:{type:"integer",minimum:0},accepted:{type:"boolean"},
  }}};
  expect(new Ajv().validate(schema,cases)).toBe(true);
  const db=new Database(":memory:");
  try{
    for(const row of cases){
      const oracle=db.query("select coalesce(min(?1,?2)>=?3,0) as accepted").get(row.workspace,row.snapshot,row.pending) as {accepted:number};
      expect(Boolean(oracle.accepted)).toBe(row.accepted);
      const check=processMatrixSnapshotDiskGuardV1(workspace,base,{measure:path=>facts(path,path===base?row.snapshot:row.workspace),now:()=>0});
      if(row.accepted)expect(()=>check(0,row.pending)).not.toThrow();
      else expect(()=>check(0,row.pending)).toThrow();
    }
  }finally{db.close();}
});

test("a later physical drop refuses capture and released in-flight bytes do not remain booked",()=>{
  let headroom=120,at=0;
  const check=processMatrixSnapshotDiskGuardV1(workspace,base,{measure:path=>facts(path,headroom),now:()=>at});
  check(0,100);
  check(100,0);
  headroom=20;
  at=60_000;
  expect(()=>check(100,21)).toThrow("matrix.capture-hard-watermark");
  expect(()=>check(100,20)).not.toThrow();
  headroom=-1;
  at*=2;
  expect(()=>check(120,0)).toThrow("matrix.capture-hard-watermark");
});

test("the enforcing hard state still refuses during recovery above the numeric mark",()=>{
  const check=processMatrixSnapshotDiskGuardV1(workspace,base,{measure:path=>facts(path,1_000),hostHard:()=>true});
  expect(()=>check(0,0)).toThrow("matrix.capture-hard-watermark");
});

test("fresh capture refuses an authored command before reading storage while exact argv stays intact",async()=>{
  const exact=["dev","process-matrix","--source-cut="+"a".repeat(64)];
  const run=async(selected:readonly string[])=>selected;
  expect(await withFreshProcessMatrixArgumentsV1(workspace,exact,{SEMIO_SCRIPT_CAPABILITIES:"{}"},run)).toBe(exact);
  await expect(withFreshProcessMatrixArgumentsV1(workspace,exact.slice(0,2),{SEMIO_SCRIPT_CAPABILITIES:"{}"},run)).rejects.toThrow("matrix.capture-requires-fresh-invocation");
  await expect(withFreshProcessMatrixArgumentsV1(workspace,[...exact.slice(0,2),"--capture-cut="+"b".repeat(64)],{SEMIO_SCRIPT_CAPABILITIES:"{}"},run)).rejects.toThrow("matrix.capture-requires-fresh-invocation");
});

test("the Process capture option selects exactly one lowercase digest",()=>{
  using db=new Database(":memory:");
  const oracle=db.query<{selection:string},[string]>(`WITH request AS (SELECT ?1 AS argv, json_extract(?1,'$[2]') AS option)
    SELECT CASE WHEN json_extract(argv,'$[0]') IS NOT 'dev' OR json_extract(argv,'$[1]') IS NOT 'process-matrix' THEN 'unchanged'
    WHEN json_array_length(argv)=2 THEN 'fresh'
    WHEN option IS '--capture-cut' OR option LIKE '--capture-cut=%' THEN CASE WHEN json_array_length(argv)=3 AND length(substr(option,15))=64 AND substr(option,15) NOT GLOB '*[^0-9a-f]*' THEN 'exact' ELSE 'invalid' END
    ELSE 'unchanged' END AS selection FROM request`);
  for(const row of captureCases){
    const selection=oracle.get(JSON.stringify(row.argv))?.selection;
    expect(selection,row.name).toBe(row.selection);
    expect(processMatrixSourceReserveMegabytesV1(row.argv),row.name).toBe(selection==="fresh"||selection==="exact"?sourceReserve:undefined);
    if(row.selection==="invalid")expect(()=>processMatrixCaptureRequestV1(row.argv),row.name).toThrow("matrix.capture-cut-digest");
    else {
      const request=processMatrixCaptureRequestV1(row.argv);
      expect(request,row.name).toEqual(row.selection==="fresh"?{}:row.selection==="exact"?{expectedDigest:row.argv[2]?.split("=")[1]}:undefined);
    }
  }
});

test("the source observation has its own exact entry and refuses a forwarded invocation",async()=>{
  const command=["dev","process-matrix","--source-digest"];
  expect(isProcessMatrixSourceDigestV1(command)).toBe(true);
  expect(processMatrixSourceReserveMegabytesV1(command)).toBe(sourceReserve);
  expect(isProcessMatrixSourceDigestV1([...command,"--serve-existing"])).toBe(false);
  expect(processMatrixCaptureRequestV1(command)).toBeUndefined();
  await expect(readProcessMatrixSourceDigestV1(workspace,{SEMIO_SCRIPT_CAPABILITIES:"{}"},{})).rejects.toThrow("matrix.capture-requires-fresh-invocation");
});

test("worker readiness has its own exact entry and refuses forwarded authority",async()=>{
  const command=["dev","process-matrix","--publish-worker-readiness"];
  expect(isProcessMatrixWorkerReadinessV1(command)).toBe(true);
  expect(processMatrixSourceReserveMegabytesV1(command)).toBeUndefined();
  expect(isProcessMatrixWorkerReadinessV1([...command,"--source-digest"])).toBe(false);
  expect(isProcessMatrixSourceDigestV1(command)).toBe(false);
  expect(processMatrixCaptureRequestV1(command)).toBeUndefined();
  await expect(publishProcessMatrixWorkerReadinessCommandV1(workspace,{SEMIO_SCRIPT_CAPABILITIES:"{}"},{})).rejects.toThrow("matrix.capture-requires-fresh-invocation");
});

test("the pre-capture storage observation holds an issued release control without Hub or renderer grants",async()=>{
  const stop=new AbortController(),argv=["dev","process-matrix"],root=process.cwd();
  let observed=false;
  await preflightProcessMatrixCaptureCompilerV1(root,argv,{}, {},stop.signal,async (workspace,invocation,control)=>{
    requireIssuedResourceControlInvocationV1(control,invocation);
    const {capabilities}=readIssuedScriptProcessEnvelopeV1(invocation);
    expect(workspace).toBe(root);
    expect(capabilities.buildMode).toBe("release");
    expect(capabilities.launches).toEqual([["repo",...argv]]);
    observed=true;
  });
  expect(observed).toBe(true);
  await expect(preflightProcessMatrixCaptureCompilerV1(root,["dev","hub"],{},{},stop.signal)).rejects.toThrow("matrix.capture-requires-fresh-invocation");
  await expect(preflightProcessMatrixCaptureCompilerV1(root,argv,{SEMIO_BUILD_MODE:"prototype"},{},stop.signal)).rejects.toThrow("matrix.capture-requires-release");
});

test("the real snapshot owner consults admission before staging and charges a file before copying",async()=>{
  const output=process.env.SEMIO_TEST_ARTIFACT_DIR;
  if(!output)throw Error("Ticket output required");
  const scratch=await mkdtemp(join(output,"mx-")),live=join(scratch,"w"),entry="source",data="source bytes";
  const environment={SEMIO_LAND_CACHE:scratch,SEMIO_LANGUAGE:"en"},snapshotBase=checkoutSnapshotBaseV1(live,environment);
  const request={workspace:live,state:join(scratch,"m"),environment,entries:[entry],settle:false as const,observation:{settleMilliseconds:0},retention:{minimumFreeBytes:0}};
  let ownsSnapshotBase=false;
  try{
    await mkdir(live);
    await writeFile(join(live,entry),data);
    const refused=Error("admission");
    await expect(captureCheckoutSnapshotV1({...request,guardWrite:()=>{throw refused;}})).rejects.toBe(refused);
    await expect(lstat(snapshotBase)).rejects.toMatchObject({code:"ENOENT"});
    ownsSnapshotBase=true;
    let pending=0;
    await expect(captureCheckoutSnapshotV1({...request,guardWrite:(_copied,bytes)=>{if(bytes>0){pending=bytes;throw refused;}}})).rejects.toBe(refused);
    expect(pending).toBe(Buffer.byteLength(data));
    expect((await readdir(snapshotBase)).filter(name=>name.startsWith(".t")||/^[a-f0-9]{12}$/u.test(name))).toEqual([]);
  }finally{if(ownsSnapshotBase)await rm(snapshotBase,{recursive:true,force:true});await rm(scratch,{recursive:true,force:true});}
});


test("a native fresh run can bypass fleet bindings while exact cuts stay portable",async()=>{
 const {captureUsesPortableBindingsV1}=await import("../🟦️.ts");
 const {default: cases}=await import("./capture-modes.json");
 const schema={type:"array",items:{type:"object",additionalProperties:false,required:["capture","fleet","portable"],properties:{capture:{enum:["fresh","exact"]},fleet:{enum:[null,"read","off"]},portable:{type:"boolean"}}}};
 expect(new Ajv().validate(schema,cases)).toBe(true);
 for(const row of cases)expect(captureUsesPortableBindingsV1(row.capture==="exact"?{expectedDigest:"a".repeat(64)}:{},{SEMIO_FLEET_FETCH:row.fleet??undefined})).toBe(row.portable);
});
