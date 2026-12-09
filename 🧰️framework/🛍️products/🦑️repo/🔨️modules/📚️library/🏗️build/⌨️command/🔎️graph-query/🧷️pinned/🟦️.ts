import {answerKernelCheckV1} from "../../📥️entry/✅️check/🟦️.ts";
import {runCapturedCommandKernelV1,type CapturedBuildCommandProofV1} from "../../📥️entry/🪪️original/🟦️.ts";
import {withRepositoryCommandDiagnosticsV1,withRepositoryCommandEnvironmentV1} from "../../📥️context/🟦️.ts";
import {withTicketBuildLeaseV1} from "../../../🔒️leases/🎫️ticket-build/🟦️.ts";
import {pinnedGraphQueryV1} from "../../../🕸️graph/🚦️current/🟦️.ts";
import {parseBuildInvocationV1} from "../../../🧭️invocation/🟦️.ts";
import {buildOptionV1} from "../../../🧭️selection/📥️options/🟦️.ts";
import {runPinnedBuildGraphQueryV1} from "./📥️query/🟦️.ts";
import { refuseBuildV1 } from "../../../📖️texts/🟦️.ts";

/** 🔎️ Runs a pinned graph query inside the captured reader's source and invocation custody. */
export async function runCapturedBuildSourceV1(args:readonly string[],proof:CapturedBuildCommandProofV1):Promise<void>{
 if(answerKernelCheckV1(args,proof))return;
 await runCapturedCommandKernelV1(args,proof,import.meta.semioCapturedImplementationIdentity,import.meta.semioCapturedLoaderIdentity,async(root,argv,parent,phase)=>{
  const {args:parsed}=parseBuildInvocationV1(argv,process.env);
  await withTicketBuildLeaseV1(root,parsed,()=>withRepositoryCommandDiagnosticsV1(root,parent,phase,actual=>withRepositoryCommandEnvironmentV1(root,argv,parent,actual,async({selected,resolved,invocation})=>{
   const args=resolved.args,environment=selected.graphPolicy===undefined?process.env:{...process.env,SEMIO_BUILD_GRAPH_POLICY:selected.graphPolicy};
   if(!pinnedGraphQueryV1(args,environment))throw refuseBuildV1("invalid","command.original-pinned-graph-query-required");
   await runPinnedBuildGraphQueryV1(root,args,invocation,actual);
  }),{diagnostics:Boolean(buildOptionV1(parsed,"file"))}),{signal:phase.signal,notice:line=>console.error(line)});
 });
}
