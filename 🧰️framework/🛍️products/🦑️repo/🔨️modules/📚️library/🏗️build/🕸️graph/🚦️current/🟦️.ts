import generationPin from "../🕰️generations/🧷️pin/🧬️schema/🔣️.json" with {type:"json"};

/** 🔓️ Defers the expensive grant for a current graph until the original reader finds a sealed generation.
 * @see ../../🌡️host-capacity/🧪️tests/🔓️sealed-read/🟦️.ts */
export function sealedCurrentReadV1(args:readonly string[],environment:Readonly<Record<string,string|undefined>>):boolean{
 const [operation,subject,name]=args;
 const graph=operation==="graph",names=operation==="show"&&(subject==="projects"||subject==="targets");
 if(!graph&&!names&&!(operation==="show"&&subject==="project"&&name&&!name.startsWith("-")))return false;
 if(environment.SEMIO_BUILD_REUSE_GRAPH==="true"||environment[generationPin.definitions.Policy.const.environment]!==undefined||graph&&environment.SEMIO_BUILD_GRAPH_VERIFY==="1")return false;
 let policy=environment.SEMIO_BUILD_GRAPH_POLICY;
 for(let index=0;index<args.length&&args[index]!=="--";index++){
  if(args[index]==="--graph-policy")policy=args[++index]??"";
  else if(args[index]!.startsWith("--graph-policy="))policy=args[index]!.slice("--graph-policy=".length);
 }
 return policy==="current"||policy===undefined&&(graph||names);
}

