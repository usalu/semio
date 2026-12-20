import{GENERATION_POLICY_V1}from"../🧱️guards/🟨️.mjs";

/** 🚦️ Reads the graph policy from `--graph-policy fresh|current` (before `--`) or the environment; `--graph` is taken by the portable dry-run alias. Returns the policy, whether anything chose it and the remaining arguments. A leaf of the generation load: the command invocation needs only this reading and must not reach the load of the graph.
 * @see ../🔌️load/🟨️.mjs the load that re-exports it */
export function extractGraphPolicyV1(args,environment){
 let policy=environment.SEMIO_BUILD_GRAPH_POLICY??"fresh",explicit=environment.SEMIO_BUILD_GRAPH_POLICY!==undefined;const remaining=[];
 for(let index=0;index<args.length;index++){
  const argument=args[index];
  if(argument==="--"){remaining.push(...args.slice(index));break;}
  if(argument==="--graph-policy"){policy=args[++index]??"";explicit=true;continue;}
  if(argument.startsWith("--graph-policy=")){policy=argument.slice("--graph-policy=".length);explicit=true;continue;}
  remaining.push(argument);
 }
 if(!GENERATION_POLICY_V1.policies.includes(policy))throw Error("Graph policy fresh or current required: "+policy);
 return{policy,explicit,args:remaining};
}
