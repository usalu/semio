import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { lstat, readFile } from "node:fs/promises";
import { isAbsolute, join } from "node:path";
import { runBimSourceHandoffV1 } from "./bim-candidate-source-run.ts";
import {establishedNativeFollowups} from "./bim-release-successor.ts";
import {repairedSuccessorSourceLayersV1} from "./bim-repaired-release-layers.ts";
import { withBimContinuationLeaseV1 } from "./bim-lock-continuation.ts";

const digest=/^[a-f0-9]{64}$/u;
const sha=(body:Uint8Array)=>Bun.SHA256.hash(body,"hex");
const parse=(body:Uint8Array)=>JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(body));
const selectionPin="1c997d5584cae6b1dba4ab624fbbd070bc60ff55de9c256c044de04dbc0a70ce";
const anchorPin="6f733090ecfaac5e3da21aeb6ecb79dfd030d2ddbdd480d51d8a706bdc547eaf";
const inventoryPin="f798f3a0fbe288014e0e2a422db3cff93ed65a205c8d045b582696cebc412f5a";
const approvedReview="66996cce4c4ac6e325b255363c6b0c96d63738a796b3a6b36ec3490676f5a87a";
const sourceRunnerPin="d0d58902896b393bcaffd5acc85fef2f0276619b9ae5b966c7770d945c59e0ac";
const layerSelectorPin="923268659d101c08035c850292b833f0aec0b71e12b722198003a90993db8c52";
const resolver="20261231T160934492Z-52946-eoa579";
const launcher="bim-ifc-successor-handoff.ts";
const approvedLauncherPin="25ed5c3d738f83819ed7f23a77f3f3a16148206e84644dcc6f3acba32810a49b";
const approvedReportPin="63bc94f44fbc4bfd00362ec7bbbe5a543ea514594992e1daf962565fa567035a";
type Request=Readonly<{folder:string;workspace:string;reportPin:string;launcherPin:string;signal:AbortSignal}>;
type Read=(path:string)=>Promise<Uint8Array|undefined>;
type Execute=(script:string,args:string[])=>Promise<void>;
type Ports=Readonly<{read:Read;execute:Execute;lease<T>(path:string,body:()=>Promise<T>):Promise<T>}>;
type Preview=Readonly<{previewPath:string;previewPin:string}>;

async function pinned(read:Read,path:string,pin:string,description:string){
  const body=await read(path);
  assert.ok(body && sha(body)===pin,description+" differs from its pin");
  return body;
}

async function prepare(input:Request,read:Read,execute:Execute):Promise<Preview>{
  const {folder,workspace,reportPin,launcherPin,signal}=input;
  signal.throwIfAborted();
  assert.ok(isAbsolute(folder)&&isAbsolute(workspace)&&digest.test(reportPin)&&digest.test(launcherPin),"Expected exact workspace and review pins");
  assert.equal(launcherPin,approvedLauncherPin,"Unapproved IFC launcher pin");
  assert.equal(reportPin,approvedReportPin,"Unapproved native report pin");
  const root=join(folder,"🗑️generated"), reportPath=join(root,"bim-lock-verification-frozen-anw-pre-landing.json");
  await pinned(read,join(folder,launcher),launcherPin,"IFC launcher");
  await pinned(read,join(folder,"bim-candidate-source-run.ts"),sourceRunnerPin,"Source runner");
  await pinned(read,join(folder,"bim-release-successor.ts"),layerSelectorPin,"Source layer selector");
  await pinned(read,join(folder,"bim-repaired-release-layers.ts"),"31eed471804fe9f1abf67580d1fdc069ea65ca2d92a8f7dbf60d2ae41aa1c10b","Repaired source selector");
  const selection=parse(await pinned(read,join(root,"bim-release-selection-r09.json"),selectionPin,"Approved selection"));
  assert.ok(selection.schema==="semio.bim.release-revision/v1" && selection.revision==="r09" &&
    selection.anchorPin===anchorPin && selection.reviewPin===approvedReview,"Expected the approved r09 selection");
  const run=await read(join(workspace,".cache","f","runs",resolver,"run.json"));
  assert.ok(run,"Native resolver record is missing");
  const native=parse(run);
  assert.ok(native.id===resolver && native.state==="finished" && native.exitCode===0,"Native resolver did not finish");
  const report=parse(await pinned(read,reportPath,reportPin,"Approved native report"));
  assert.equal(report.nativeCustody?.id,resolver,"Report belongs to another native run");

  const layers=repairedSuccessorSourceLayersV1(folder,selection.reviewPin).slice(0,5);
  const previewPath=join(root,"bim-candidate-source-ifc-preview.json");
  assert.equal(layers.at(-1)?.output,previewPath,"Unexpected preview layer");
  const result=await runBimSourceHandoffV1({root,anchorPath:join(root,"anw-source.json"),anchorPin,reportPath,reportPin,
    reviewPin:inventoryPin,followups:establishedNativeFollowups,layers,signal},{read,execute});
  assert.equal(result.path,previewPath);
  return {previewPath,previewPin:result.pin};
}

class SourcePending extends Error {
  constructor(readonly script:string,readonly output:string){super("An exact source receipt is pending");}
}

/** 🔎 Validates existing source receipts and identifies the first missing output without acquiring a write lease. */
export async function inspectBimIfcDirectContinuationV1(input:Request,read:Read){
  try {
    const preview=await prepare(input,read,async(script,args)=>{
      throw new SourcePending(script,script==="bim-candidate-assembly.ts"?
        join(input.folder,"🗑️generated","bim-candidate-source.json"):args[4]!);
    });
    return {status:"preview-ready" as const,...preview};
  } catch (error) {
    if (!(error instanceof SourcePending)) throw error;
    return {status:"waiting-source" as const,script:error.script,output:error.output};
  }
}

/** 🪜 Reuses the approved preview ancestry and runs the existing full IFC release once. */
export async function runBimIfcDirectContinuationV1(input:Request,ports:Ports):Promise<Preview>{
  input.signal.throwIfAborted();
  assert.ok(isAbsolute(input.folder)&&isAbsolute(input.workspace),"Expected absolute release paths");
  const root=join(input.folder,"🗑️generated");
  return ports.lease(join(root,"bim-ifc-successor-watch-owner"),async()=>{
    const preview=await ports.lease(join(root,"bim-lock-continuation-owner"),()=>prepare(input,ports.read,ports.execute));
    input.signal.throwIfAborted();
    await pinned(ports.read,join(input.folder,launcher),input.launcherPin,"IFC launcher");
    await ports.execute(launcher,[preview.previewPin]);
    input.signal.throwIfAborted();
    return preview;
  });
}

async function main(args:string[]){
  const [mode,reportPin,launcherPin,...rest]=args;
  assert.ok((mode==="--inspect" || mode==="--run") && reportPin && launcherPin && rest.length===0,
    "Provide --inspect or --run, the approved native report pin and the exact IFC launcher pin");
  const controller=new AbortController(),{signal}=controller;
  const stop=()=>controller.abort(new Error("Corrected BIM continuation cancelled"));
  process.once("SIGINT",stop);
  process.once("SIGTERM",stop);
  const folder=import.meta.dirname;
  const input={folder,workspace:process.cwd(),reportPin,launcherPin,signal};
  const read=async(path:string)=>{
    signal.throwIfAborted();
    try {
      assert.ok((await lstat(path)).isFile(),"Expected a physical handoff input");
      return await readFile(path,{signal});
    } catch (error) {
      if((error as NodeJS.ErrnoException).code==="ENOENT")return undefined;
      throw error;
    }
  };
  const execute=async(script:string,parameters:string[])=>{
    signal.throwIfAborted();
    const child=spawn("repo",["tools","exec","--light","bun","--",join(folder,script),...parameters],
      {signal,stdio:"inherit",env:{...process.env,SEMIO_LANGUAGE:"en"}});
    let failure:Error|undefined;
    const status=await new Promise<number|null>(finish=>{
      child.once("error",error=>{failure=error});
      child.once("close",finish);
    });
    if(failure)throw failure;
    assert.equal(status,0,"Corrected BIM phase failed: "+script);
  };
  try {
    const result=mode==="--inspect"?await inspectBimIfcDirectContinuationV1(input,read):
      await runBimIfcDirectContinuationV1(input,{read,execute,lease:withBimContinuationLeaseV1});
    console.log(JSON.stringify(result));
  } finally {process.off("SIGINT",stop);process.off("SIGTERM",stop);}
}

if(import.meta.main)await main(process.argv.slice(2));
