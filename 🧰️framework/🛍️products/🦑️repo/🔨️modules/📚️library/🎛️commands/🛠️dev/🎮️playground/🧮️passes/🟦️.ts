import { refuseDevV1 } from "../../📖️texts/🟦️.ts";
/** 🧭️ Isolates an explicit fresh host component while retaining normal missing-component work. */
export function playgroundComponentPassesV1(host:string,missing:ReadonlySet<string>,freshLane:boolean,strategy:"grouped"|"per-component"="grouped"):readonly Readonly<{selected:ReadonlySet<string>;freshLane:boolean}>[]{
 const remaining=new Set(missing),passes:Readonly<{selected:ReadonlySet<string>;freshLane:boolean}>[]=[];
 if(freshLane){if(!host)throw refuseDevV1("failed","playground.fresh-playground-component-requires-its-host");passes.push({selected:new Set([host]),freshLane:true});remaining.delete(host);}
 if(strategy==="per-component"){
  if(remaining.delete(host))passes.push({selected:new Set([host]),freshLane:false});
  for(const id of remaining)passes.push({selected:new Set([id]),freshLane:false});
 }else if(remaining.size)passes.push({selected:remaining,freshLane:false});
 return passes;
}

/** 🔍️ Rechecks ordinary planned passes immediately before their build. */
export async function runPlaygroundComponentPassesV1(passes:readonly Readonly<{selected:ReadonlySet<string>;freshLane:boolean}>[],pinned:boolean,missing:(selected:ReadonlySet<string>)=>ReadonlySet<string>,build:(selected:ReadonlySet<string>,freshLane:boolean)=>Promise<void>):Promise<void>{
 for(const pass of passes){
  const selected=pinned||pass.freshLane?pass.selected:missing(pass.selected);
  if(selected.size)await build(selected,pass.freshLane);
 }
}

/** 🎯️ Requires activation before serving a prepared playground whose receipt omits any component. */
export function playgroundActivationRequiredV1(
  variant: string,
  profile: "prototype" | "release",
  componentIds: Iterable<string>,
  receipt: Readonly<{ variant: string; profile: string; plugins: readonly Readonly<{ pluginId: string }>[] }> | undefined,
): boolean {
  if (receipt?.variant !== variant || receipt.profile !== profile) return true;
  const activated = new Set(receipt.plugins.map(row => row.pluginId));
  for (const id of componentIds) if (!activated.has(id)) return true;
  return false;
}
