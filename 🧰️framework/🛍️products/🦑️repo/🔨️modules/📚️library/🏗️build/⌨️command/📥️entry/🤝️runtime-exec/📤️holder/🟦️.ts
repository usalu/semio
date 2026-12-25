import {lstatSync} from "node:fs";
import {requireIssuedResourceControlInvocationV1,type ScriptInvocation} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type {ResourceLeaseControl} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {withOwnedResidentCommandChannelV1,readOwnedCommandChannelLineV1,streamOwnedCommandChannelV1,writeOwnedCommandChannelV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

const protocol=schema.$defs.Protocol.const;

/** 📤️ Holds the parent-issued runtime and delivers sealed source alongside its private channel. The holding side of the channel: a leaf of the receiving side (`../🟦️.ts`), so a kernel that only receives never reaches the cut bootstrap this side asks.
 * @see ../🟦️.ts the receiving side */
export async function withHeldExecKernelV1(invocation:ScriptInvocation,control:ResourceLeaseControl,argv:readonly string[],environment:Readonly<Record<string,string|undefined>>,source:string):Promise<boolean>{
 const {heldRuntimeExecInvocationV1}=await import("../../../../../🎛️commands/🛠️dev/📸️cut/🌱️bootstrap/🟦️.ts"),facts=heldRuntimeExecInvocationV1(invocation);if(!facts)return false;
 requireIssuedResourceControlInvocationV1(control,invocation);const identity=lstatSync(facts.executionRoot,{bigint:true});if(!identity.isDirectory()||identity.isSymbolicLink())throw Error("Physical held exec runtime required");const sinks={stdout:process.stdout,stderr:process.stderr};
 const result=await withOwnedResidentCommandChannelV1(process.execPath,argv,process.cwd(),{control,env:{...environment,[protocol.environment]:"1"},output:{maximumBytes:65536,maximumLines:512},auxiliaryInput:{version:1,text:source},sinks},async channel=>{
  const line=await readOwnedCommandChannelLineV1(channel);if(line===null||Buffer.byteLength(line)>protocol.maximumFrameBytes)throw Error("Bounded held exec hello required");const hello=JSON.parse(line) as {pid:number;nonce:string};if(validateJsonSchemaSubset(schema.$defs.Hello,hello).length||hello.pid!==channel.pid)throw Error("Exact held exec child required");
  requireIssuedResourceControlInvocationV1(control,invocation);if(!heldRuntimeExecInvocationV1(invocation))throw Error("Live held exec parent required");const current=lstatSync(facts.executionRoot,{bigint:true});if(!current.isDirectory()||current.isSymbolicLink()||current.dev!==identity.dev||current.ino!==identity.ino)throw Error("Held exec runtime identity changed");
  const frame={version:1,kind:"held-exec",parent:process.pid,nonce:hello.nonce,runtimeDigest:facts.runtimeDigest,bindingDigest:facts.bindingDigest,device:String(identity.dev),inode:String(identity.ino)};if(validateJsonSchemaSubset(schema.$defs.Frame,frame).length)throw Error("Closed held exec frame required");await streamOwnedCommandChannelV1(channel,sinks);await writeOwnedCommandChannelV1(channel,{version:1,text:JSON.stringify(frame)+"\n"});
 });
 if(result.value.status!==0)throw Error("Held exec kernel failed: "+String(result.value.status??result.value.signal));return true;
}
