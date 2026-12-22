import {mkdtemp, realpath, rm} from "node:fs/promises";
import {isAbsolute, join} from "node:path";
import {tmpdir} from "node:os";
import {captureOwnedCommandResultV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {requireIssuedResourceControlInvocationV1,type ScriptInvocation} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {registeredToolExecutableV1} from "../../../../../../../../🔨️modules/🏃️process/🧰️tools/🏃️run/🟦️.ts";
import {profileMarkV1,profilePhaseV1} from "../../../⏱️profile/🟨️.mjs";
import type {SourceInventoryV1} from "../🏗️compiler/🟦️.ts";
import policy from "../🧬️schema/🔣️.json" with {type:"json"};
import transport from "./🔣️.json" with {type:"json"};
import { refuseBuildV1 } from "../../../📖️texts/🟦️.ts";

const port = transport.definitions.Port.const;
export const sourceSnapshotFileVariableV1 = port.snapshotEnvironment;

/** 🧰️ Resolves the build launcher’s materializer through the same repository tool registry. */
export function nativeSourceMaterializerV1(root:string, environment:Readonly<Record<string,string|undefined>>): string|undefined {
 const executable=environment[port.environment];
 if(!executable||!isAbsolute(executable))return undefined;
 try {return registeredToolExecutableV1("repo", root)===executable?executable:undefined;}
 catch(error){if((error as {code?:string}).code==="tool-missing")return undefined;throw error;}
}

/** 🧱️ Spools a verified snapshot for the original build command and retires it after the child has drained. */
export async function withNativeSourceSnapshotV1(executable:string, inventory:SourceInventoryV1, original:ScriptInvocation, control:ResourceLeaseControl, contents:string, use:(snapshot:Readonly<{file:string;sha256:string;bytes:number}>)=>Promise<void>):Promise<boolean>{
 requireIssuedResourceControlInvocationV1(control,original);
 checkResourceLeaseControl(control);
 const directory=await mkdtemp(join(await realpath(tmpdir()),`semio-source-${process.pid}-`)),file=join(directory,"snapshot.json");
 let failed=false;
 try{
  checkResourceLeaseControl(control);
  const bytes=Buffer.from(JSON.stringify({...inventory,contents,output:file}));
  if(bytes.length>port.maximumInventoryBytes)return false;
  const result=await profilePhaseV1("source.materialize.native",()=>captureOwnedCommandResultV1(executable,[port.argument],inventory.root,{
   control,env:{},input:{version:1,base64:bytes.toString("base64")},output:{maximumBytes:1024,maximumLines:1},
  }));
  checkResourceLeaseControl(control);
  if(result.status===port.unavailable&&result.signal===null)return false;
  if(result.status!==0||result.signal!==null||result.stderr!=="")throw refuseBuildV1("failed","source.native-source-materialization-failed");
  const receipt=JSON.parse(result.stdout);
  if(!receipt||Object.keys(receipt).length!==3||receipt.version!==1||typeof receipt.sha256!=="string"||!/^[a-f0-9]{64}$/u.test(receipt.sha256)
     ||!Number.isSafeInteger(receipt.bytes)||receipt.bytes<1||receipt.bytes>policy.definitions.Policy.const.maximumSnapshotBytes)throw refuseBuildV1("invalid","source.bounded-materialized-source-receipt-required");
  requireIssuedResourceControlInvocationV1(control,original);
  profileMarkV1("source.materialized","native:"+receipt.bytes);
  await use({file,sha256:receipt.sha256,bytes:receipt.bytes});
  return true;
 }catch(error){failed=true;throw error;}
 finally{try{await rm(directory,{force:true,recursive:true});}catch(error){if(!failed)throw error;}}
}
