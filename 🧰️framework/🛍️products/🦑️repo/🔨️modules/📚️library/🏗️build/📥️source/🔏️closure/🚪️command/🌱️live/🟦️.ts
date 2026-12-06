import{relative,resolve}from"node:path";
import{repositoryCommandKernelV1}from"../../../../⌨️command/🧭️selection/🟦️.ts";
import{parseBuildInvocationV1}from"../../../../🧭️invocation/🟦️.ts";
import{buildOptionV1}from"../../../../🧭️selection/🟦️.ts";
import{tryLiveCurrentGraphQueryV1}from"../../../../⌨️command/🔎️graph-query/🚪️current/🌱️live/🟦️.ts";
import catalogueSchema from"../../../../🕸️graph/🕰️generations/📖️documents/📡️worker/🔣️.json"with{type:"json"};
import type{ScriptInvocation}from"../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type{ResourceLeaseControl}from"../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";

/** 🌱️ Answers a live current graph query from a retained generation before any command source is captured; otherwise reports whether the captured source must carry the catalogue data. Only the live implementation mode asks, so the closure of a pinned or sealed command never contains the graph loader. */
export async function answerLiveCurrentGraphQueryV1(workspace:string,entry:string,args:readonly string[],original:ScriptInvocation,control:ResourceLeaseControl,environment:Readonly<Record<string,string|undefined>>=process.env):Promise<Readonly<{answered:boolean;catalogueData:boolean}>>{
 const policy=catalogueSchema.definitions.Policy.const;
  let catalogueData=false;
  if(environment[policy.environment]===String(policy.version)){
   const kernel=repositoryCommandKernelV1(args,environment);
   const selected=parseBuildInvocationV1(args,environment).args;
   const current=kernel.kind==="graph-current"&&relative(resolve(workspace),kernel.entry).replaceAll("\\","/")===entry;
   const show=current&&selected[0]==="show",whole=current&&selected[0]==="graph"&&(selected.includes("--json")||buildOptionV1(selected,"file")!==undefined);
   const catalogue=show&&(selected[1]==="projects"||selected[1]==="targets"),project=show&&selected[1]==="project";
   catalogueData=catalogue&&!buildOptionV1(selected,"file");
   if((catalogue||whole)&&environment[policy.workspaceEnvironment]==="1"||project&&environment[policy.projectEnvironment]===String(policy.projectProtocol)){
    if(await tryLiveCurrentGraphQueryV1(workspace,args,original,control))return{answered:true,catalogueData};
   }
  }
  return{answered:false,catalogueData};
}
