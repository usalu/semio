import {lstat, mkdtemp, readFile, realpath, rm} from "node:fs/promises";
import {join} from "node:path";
import {tmpdir} from "node:os";
import {captureOwnedCommandResultV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import {checkResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {withIssuedResourceControlV1,type ScriptInvocation} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {limitsRelativeV1,type LimitsInventoryV1} from "../🟦️.ts";
import transport from "../🔣️.json" with {type:"json"};
import policy from "../../🔣️.json" with {type:"json"};
import { refuseBuildV1 } from "../../../📖️texts/🟦️.ts";

const port=transport.definitions.Worker.const;

/** 📁️ Reads a complete inventory from one finite, owned native process. */
export async function nativeLimitsInventoryV1(executable:string, root:string, paths:readonly string[], invocation:ScriptInvocation):Promise<LimitsInventoryV1|undefined>{
 return withIssuedResourceControlV1(invocation,"limits:inventory",0,async control=>{
  checkResourceLeaseControl(control);
  const source=await realpath(root),scratch=await mkdtemp(join(await realpath(tmpdir()),"limits-sources-")),output=join(scratch,"inventory.json");
  let failed=false;
  try{
   const payload=Buffer.from(JSON.stringify({version:1,paths,output}));
   if(payload.length>port.maximumRequestBytes||output.length>256)return undefined;
   const result=await captureOwnedCommandResultV1(executable,[port.argument],source,{control,env:{},input:{version:1,base64:payload.toString("base64")},output:{maximumBytes:1024,maximumLines:1}});
   checkResourceLeaseControl(control);
   if(result.status===port.unavailable&&result.signal===null)return undefined;
   if(result.status!==0||result.signal!==null||result.stderr!=="")throw refuseBuildV1("failed","limits.native-limits-inventory-failed");
   const receipt=JSON.parse(result.stdout),facts=await lstat(output);
   if(receipt?.version!==1||Object.keys(receipt).length!==2||!facts.isFile()||facts.size!==receipt.bytes||facts.size<1||facts.size>port.maximumInventoryBytes)throw refuseBuildV1("invalid","limits.invalid-limits-inventory-receipt");
   const row=JSON.parse(await readFile(output,{encoding:"utf8",signal:control.signal}));
   const path=(value:unknown):value is string=>typeof value==="string"&&value.length<=256&&limitsRelativeV1(value)===value;
   if(!row||Object.keys(row).length!==4||!Array.isArray(row.files)||!Array.isArray(row.manifests)||!Array.isArray(row.inputs)||typeof row.truncated!=="boolean"
      ||row.files.length+row.manifests.length>policy.limits.maximumFiles||!row.files.every(path)||!row.manifests.every(path)
      ||!row.inputs.every((input:unknown)=>typeof input==="object"&&input!==null&&Object.keys(input).length===2&&"path" in input&&path(input.path)&&"directory" in input&&typeof input.directory==="boolean"))throw refuseBuildV1("invalid","limits.invalid-limits-inventory");
   checkResourceLeaseControl(control);
   return row;
  }catch(error){failed=true;throw error;}
  finally{try{await rm(scratch,{force:true,recursive:true});}catch(error){if(!failed)throw error;}}
 });
}
