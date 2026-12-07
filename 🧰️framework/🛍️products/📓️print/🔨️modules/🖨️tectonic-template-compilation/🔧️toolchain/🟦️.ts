import type { ScriptInvocation } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { createIssuedResourceControlV1 } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { captureOwnedCommandV1 } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️owned-execution/🟦️.ts";
import { withPrintOperationV1, withPrintStorageTaskV1 } from "../../../📦️artifacts/🎛️operation/🟦️.ts";
import type { ResourceLeaseControl } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import { withPreparedPrintMaterialV1 } from "../../../📦️artifacts/📥️material/📤️producer/🟦️.ts";
import { printScratchOwnerV1 } from "../../../📦️artifacts/🟦️.ts";
import { tectonicDistributionV1 } from "../../../📦️artifacts/📥️material/🟦️.ts";
import { withArtifactScratchV1, withArtifactDestinationTaskV1 } from "../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/💾️storage/🟦️.ts";

import printSchema from "./🧬️schema/🔣️.json" with {type:"json"};
import hookSchema from "../../../../🦑️repo/🔨️modules/📚️library/🏗️build/🧰️tool-setup/⏱️hook-bound/🧬️schema/🔣️.json" with {type:"json"};

type VerificationMaterial = Readonly<{
 executable:string;
 directory:string;
 environment:Readonly<Record<string,string|undefined>>;
 version:string;
 control:ResourceLeaseControl;
 recheck:()=>Promise<void>;
}>;

async function withVerificationMaterial<T>(workspace:string,invocation:ScriptInvocation,phaseControl:ResourceLeaseControl,phase:(index:number)=>void,
 run:(material:VerificationMaterial)=>Promise<T>,afterRecheck:()=>void=()=>{}):Promise<T>{
 phase(0);
 const result=await withPrintOperationV1({workspace,invocation,phaseControl,kind:"toolchain"},(operation,actualPhase)=>{
  phase(1);
  return withPrintStorageTaskV1(operation,actualPhase,(accepted,context)=>{
   const diagnostics=context.store("diagnostics");phase(2);
   return withArtifactScratchV1({workspace:context.workspace,invocation,storage:diagnostics.storage,control:diagnostics.control,phaseControl:context.phaseControl,
    request:{version:1,mode:context.mode,owner:printScratchOwnerV1("verify-tectonic")}},destination=>withArtifactDestinationTaskV1(destination,invocation,sink=>{
    phase(3);
    return withPreparedPrintMaterialV1(accepted,"tectonic",sink.control,async material=>{
     if(!material.executable)throw Error("Actual retained Tectonic executable required");
     const environment={...context.store("tools").environment,...sink.environment};
     delete environment.SEMIO_SCRIPT_PROCESS_INVOCATION;
     phase(4);
     const value=await run({executable:material.executable,directory:sink.directory,environment,
      version:tectonicDistributionV1(process.platform,process.arch).version,control:material.control,recheck:material.recheck});
     phase(5);
     await material.recheck();
     afterRecheck();
     return value;
    });
   }));
  });
 });
 phase(6);
 return result;
}

/** 🏃️ Runs the authored verification under the caller's Original Print operation. */
export async function runVerifyScript(context: Readonly<{ root: string; repoRoot: string; invocation: ScriptInvocation }>, args:string[]): Promise<void> {
 if(args.length)throw new Error("Tectonic verification accepts no arguments");
 const invocation=context.invocation,phase=(index:number)=>console.log(hookSchema.definitions.TectonicPhases.const[index]);
 await withVerificationMaterial(context.repoRoot,invocation,createIssuedResourceControlV1(invocation,"print:toolchain:verify",0),phase,async material=>{
  const output=await captureOwnedCommandV1(material.executable,["--version"],material.directory,{control:material.control,env:material.environment,
   output:{maximumBytes:65536,maximumLines:256}});
  if(output.trim()!==`Tectonic ${material.version}`)throw Error("Prepared Tectonic version mismatch");
 },()=>console.log("Verified pinned Tectonic executable PASS"));
}

const custody=printSchema.$defs.VerificationCustody.const;

function frame(value:object):void {
 process.stdout.write(custody.prefix+JSON.stringify(value)+"\n");
}

async function release(token:string,signal:AbortSignal):Promise<void>{
 const chunks:Buffer[]=[];
 let bytes=0;
 const stop=()=>process.stdin.destroy();
 signal.throwIfAborted();
 signal.addEventListener("abort",stop,{once:true});
 try {
  for await(const part of process.stdin){
   const buffer=Buffer.from(part);
   bytes+=buffer.byteLength;
   if(bytes>custody.maximumLineBytes)throw Error("Print custody release exceeds its bound");
   chunks.push(buffer);
  }
  signal.throwIfAborted();
  const raw=Buffer.concat(chunks).toString("utf8");
  if(!raw.startsWith(custody.prefix)||!raw.endsWith("\n"))throw Error("Framed Print custody release required");
  const reply=JSON.parse(raw.slice(custody.prefix.length));
  if(!reply||Array.isArray(reply)||Object.keys(reply).sort().join(",")!=="kind,token,version"||
   reply.version!==custody.version||reply.kind!==custody.release||reply.token!==token)throw Error("Matching Print custody release required");
 } finally { signal.removeEventListener("abort",stop); }
}

/** 🤝 Issues one bounded Print storage scope and settles after the attached controller releases it. */
export async function runTectonicCustodyIssuerV1(workspace:string,invocation:ScriptInvocation,control:ResourceLeaseControl,token:string):Promise<void>{
 if(token.length!==custody.tokenCharacters||!/^[a-f0-9]+$/u.test(token))throw Error("Closed Print custody token required");
 const phase=(index:number)=>process.stderr.write(hookSchema.definitions.TectonicPhases.const[index]+"\n");
 await withVerificationMaterial(workspace,invocation,control,phase,async material=>{
  const temporary=Object.fromEntries(["TMPDIR","TMP","TEMP","SEMIO_DIAGNOSTIC_DIRECTORY"].flatMap(name=>{
   const value=material.environment[name];return value===undefined?[]:[[name,value]];
  }));
  frame({version:custody.version,kind:custody.ready,token,program:material.executable,directory:material.directory,temporary});
  await release(token,material.control.signal);
 });
 frame({version:custody.version,kind:custody.settled,token});
}
