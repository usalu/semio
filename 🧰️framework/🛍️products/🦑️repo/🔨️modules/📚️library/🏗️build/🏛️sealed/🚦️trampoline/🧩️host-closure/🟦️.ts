import{parseBuildInvocationV1}from"../../../🧭️invocation/🟦️.ts";
import{repositoryCommandKernelV1,repositoryCommandKindNestsV1,repositoryCommandReadsGraphV1}from"../../../⌨️command/🧭️selection/🟦️.ts";
/** 🧩️ Selects the sealed kernels needed by a command and its graph-host child without changing inherited admission. */
export function sealedKernelClosureKindsV1(argv:readonly string[],environment:Readonly<Record<string,string|undefined>>):readonly string[]{
 const args=argv[0]==="repo"?argv.slice(1):argv,selected=parseBuildInvocationV1(args,environment).args,kernel=repositoryCommandKernelV1(args,environment),host=selected.length===3&&selected[0]==="service"&&selected[1]==="host"&&selected[2]==="run";
 if(host&&kernel.kind==="utility"&&environment.SEMIO_SEALED_PARTITION_PIN)return ["utility"];
 if(kernel.kind==="task"&&selected[0]==="run"&&repositoryCommandReadsGraphV1(args,environment))return ["task","utility"];
 if(repositoryCommandKindNestsV1(kernel.kind))return ["all"];
 return [kernel.kind];
}

/** 🛂️ Graph task roots must not hand a host an incomplete fallback partition. */
export function sealedGraphHostClosureCompleteV1(kinds:readonly string[],missing:readonly string[]):boolean{return !(kinds.includes("task")&&kinds.includes("utility")&&missing.length>0);}
