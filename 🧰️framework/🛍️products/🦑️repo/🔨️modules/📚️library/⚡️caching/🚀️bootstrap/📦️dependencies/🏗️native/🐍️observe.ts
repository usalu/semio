import {realpathSync,lstatSync} from "node:fs";
import {join} from "node:path";
import {readPhysicalFileV1,observePhysicalFileV1} from "@semio-tech/framework-filesystem/observation";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {pythonInterpreterV1,type PythonEnvironmentV1,type ToolchainHostV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🧰️toolchains/🟦️.ts";
import {pythonReadyMatchesV1,pythonReadyReceiptV1} from "./🐍️readiness.ts";
import schema from "./🐍️readiness.schema.json" with {type:"json"};

/** 👁️ Observes one receipt and interpreter; its caller retains the matching project lease. */
export async function observePythonReadyV1(plan:PythonEnvironmentV1,host:ToolchainHostV1,manifestSha256:string,lockSha256:string,control:ResourceLeaseControl):Promise<boolean>{
 const protocol=schema.definitions.Protocol.const;
 const observer=(maxBytes:number)=>({maxBytes,maxWork:Math.ceil(maxBytes/65536)+5,chunkBytes:65536,cancelled:()=>control.signal.aborted,remainingMs:()=>checkResourceLeaseControl(control)??Number.MAX_SAFE_INTEGER,onProgress:()=>{checkResourceLeaseControl(control);}});
 let receipt:Awaited<ReturnType<typeof readPhysicalFileV1>>|undefined;
 try{
  checkResourceLeaseControl(control);
  const root=lstatSync(plan.directory);
  if(!root.isDirectory()||root.isSymbolicLink())return false;
  const path=join(plan.directory,protocol.file);
  receipt=await readPhysicalFileV1(path,observer(protocol.maximumBytes));
  const value=pythonReadyReceiptV1(JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(receipt.bytes)));
  const executable=join(plan.directory,process.platform==="win32"?"Scripts/python.exe":"bin/python");
  const binary=await observePhysicalFileV1(realpathSync(executable),observer(protocol.maximumInterpreterBytes));
  const again=await observePhysicalFileV1(path,observer(protocol.maximumBytes));
  checkResourceLeaseControl(control);
  return again.sha256===receipt.claim.sha256&&again.byteLength===receipt.claim.byteLength&&pythonReadyMatchesV1(value,{version:1,project:plan.project,key:plan.key,manifestSha256,lockSha256,host,interpreterSha256:binary.sha256,interpreterVersion:pythonInterpreterV1(plan.series,host).version});
 }catch{
  checkResourceLeaseControl(control);
  return false;
 }finally{receipt?.bytes.fill(0);}
}
