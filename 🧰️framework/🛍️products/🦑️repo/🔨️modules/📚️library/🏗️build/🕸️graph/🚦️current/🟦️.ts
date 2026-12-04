import generationPin from "../🕰️generations/🧷️pin/🧬️schema/🔣️.json" with {type:"json"};

function graphQueryKindV1(args:readonly string[]):"graph"|"list"|"project"|undefined{
 const [operation,subject,name]=args;
 if(operation==="graph")return "graph";
 if(operation!=="show")return undefined;
 if(subject==="projects"||subject==="targets")return "list";
 if(subject==="project"&&name&&!name.startsWith("-"))return "project";
}

/** 🧷️ Selects the retained reader when a read-only query requests the original reusable graph. */
export function pinnedGraphQueryV1(args:readonly string[],environment:Readonly<Record<string,string|undefined>>):boolean{
 return environment.SEMIO_BUILD_REUSE_GRAPH==="true"&&graphQueryKindV1(args)!==undefined;
}

/** 🔓️ Defers the expensive grant for a current graph until the original reader finds a sealed generation.
 * @see ../../🌡️host-capacity/🧪️tests/🔓️sealed-read/🟦️.ts */
export function sealedCurrentReadV1(args:readonly string[],environment:Readonly<Record<string,string|undefined>>):boolean{
 const kind=graphQueryKindV1(args);
 if(kind===undefined)return false;
 if(environment.SEMIO_BUILD_REUSE_GRAPH==="true"||environment[generationPin.definitions.Policy.const.environment]!==undefined||kind==="graph"&&environment.SEMIO_BUILD_GRAPH_VERIFY==="1")return false;
 let policy=environment.SEMIO_BUILD_GRAPH_POLICY;
 for(let index=0;index<args.length&&args[index]!=="--";index++){
  if(args[index]==="--graph-policy")policy=args[++index]??"";
  else if(args[index]!.startsWith("--graph-policy="))policy=args[index]!.slice("--graph-policy=".length);
 }
 return policy==="current"||policy===undefined&&kind!=="project";
}

