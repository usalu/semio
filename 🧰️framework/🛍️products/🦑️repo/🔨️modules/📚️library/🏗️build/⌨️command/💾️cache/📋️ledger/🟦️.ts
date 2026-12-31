import {answerKernelCheckV1} from "../../📥️entry/✅️check/🟦️.ts";
import{runCapturedRepositoryKernelV1,type CapturedBuildCommandProofV1}from"../../📥️entry/🟦️.ts";
import{withRepositoryCommandEnvironmentV1,withRepositoryCommandDiagnosticsV1}from"../../📥️context/🟦️.ts";
/** 🕸️ Keeps isolated image collectors in command custody without opening the unrelated diagnostics image. */
export function withCacheLedgerCustodyV1(args:readonly string[],root:string,parent:Parameters<typeof withRepositoryCommandDiagnosticsV1>[1],control:Parameters<typeof withRepositoryCommandDiagnosticsV1>[2],body:Parameters<typeof withRepositoryCommandDiagnosticsV1>[3],custody:typeof withRepositoryCommandDiagnosticsV1=withRepositoryCommandDiagnosticsV1):Promise<void>{
 const areas=args.slice(2).filter(arg=>arg.startsWith("--area="));
 const graphOnly=args.length===3&&args[0]==="cache"&&args[1]==="gc"&&args[2]==="--area=graph-inference";
 const cargoOnly=args[0]==="cache"&&args[1]==="gc"&&areas.length===1&&["--area=unit-cache","--area=cargo-store","--area=component-runs"].includes(areas[0]!);
 return custody(root,parent,control,body,{diagnostics:!(graphOnly||cargoOnly)});
}
/** 📋️ Keeps workspace cache ledger ownership separate from remote and tool cache drivers. */
export async function runCapturedBuildSourceV1(args:readonly string[],proof:CapturedBuildCommandProofV1):Promise<void>{if(answerKernelCheckV1(args,proof))return;await runCapturedRepositoryKernelV1(args,proof,import.meta.semioCapturedImplementationIdentity,import.meta.semioCapturedLoaderIdentity,async(root,args,parent,phaseControl)=>withCacheLedgerCustodyV1(args,root,parent,phaseControl,phaseControl=>withRepositoryCommandEnvironmentV1(root,args,parent,phaseControl,async({resolved,invocation})=>{if(resolved.args[0]!=="cache"||!["status","gc","verify","dedupe","cas"].includes(resolved.args[1]??"")||resolved.args.includes("--tasks"))throw Error("Cache ledger command kernel required");const{buildOperationRequiresV1}=await import("../../../⚙️operations/🟦️.ts");if(buildOperationRequiresV1(resolved.args[0])==="dependencies"){const{ensureBuildEnvironmentV1}=await import("../../../🚀️bootstrap/🟦️.ts");await ensureBuildEnvironmentV1(root,invocation,phaseControl);}const{runCacheLedgerV1}=await import("../../../🧹️cache-gc/⌨️command/🟦️.ts");await runCacheLedgerV1(root,resolved.args.slice(1),invocation,phaseControl);})));}
