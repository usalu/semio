/** 🔁️ The volatile owners and paths an inventory sealed without: they changed in every follow-up round, so their paths left the membership hash and the next read observes them again. */
export type InventoryVolatileV1=Readonly<{paths:readonly string[];owners:readonly string[]}>;

/** 🔁️ What one inventory follow-up needs from its caller: one attempt (the owners it forgot are observed, every other owner answers from memory), the classification of a failure, the forgetting of the owners that read moved paths and the bounds. */
export type InventoryRoundsPortsV1<T>=Readonly<{
  attempt:(round:number,volatile:ReadonlySet<string>,lenient:boolean)=>Promise<T>;
  follow:(error:unknown)=>{readonly membership:boolean;readonly paths:readonly string[]};
  forget:(paths:readonly string[])=>readonly string[]|Promise<readonly string[]>;
  limits:Readonly<{repairRounds:number;volatileRounds:number;inventoryRounds:number}>;
  orNothing:boolean;
  lenient?:boolean;
  pinned?:(path:string)=>boolean;
  immutable?:boolean;
  pause?:(round:number,membership:boolean)=>Promise<void>;
  check?:()=>void;
  dirty?:(event:{round:number;paths:readonly string[];owners:readonly string[];streak:number})=>void;
}>;

const meets=(left:ReadonlySet<string>,right:ReadonlySet<string>)=>[...left].some(name=>right.has(name));

/** 🔁️ Follows a live tree until the inventory settles: after a failed attempt only the owners that read a moved path are forgotten (the dirty set), so the next attempt pays for them alone. When the same dirty owners (owners that nobody read are named by their paths) stay dirty for `volatileRounds` rounds in a row, or `inventoryRounds` rounds passed, every path that moved becomes volatile: the following attempts tolerate it and the inventory seals with the volatile owners and paths named instead of repeating forever. A failure that names only paths that are already tolerated cannot be followed any further (tolerating them did not change it, e.g. an owner that reads a file that stays gone), so it ends the read at once. Failures that name no path, and rounds beyond twice `inventoryRounds`, end the read as before.
 * With `ports.pinned` a moved path of the pinned input (the build infrastructure the plan runs with) is tolerated in the round that names it: the plan is committed to the state it started with, so the edit is the business of the next read and never the reason for another round.
 * With `ports.immutable` the tree is a held source snapshot that nothing can move: a failed attempt is a defect of the read and ends it at once (one attempt, no dirty set, no pause), with one exception. A membership change that names paths is never the tree moving but a remembered fact (an owner memo or checkpoint of an earlier cut of the same folder) naming a member this snapshot never held: the snapshot's own membership wins, so the owners that read those members are forgotten and observed again against the snapshot (no pause, nothing becomes volatile: the members are simply not in the cut) and the read continues; a path named a second time, or more than twice `inventoryRounds` rounds, is a defect and ends the read. Only the reads without a snapshot keep following a live tree: the queries of the graph service (`graph`, `affected`, `show_projects`, the MCP tools), every command outside the snapshot policy, `SEMIO_SOURCE_SNAPSHOT_MODE=off`, a capture that failed or was inconsistent, and the overlay roots.
 * @see ../../../📸️snapshot/📌️read/🟦️.ts
 * With `ports.lenient` a tree whose members never stop moving still seals: when twice `inventoryRounds` rounds passed and the failure is a membership change, the next attempt runs lenient (it names every member that vanished meanwhile to the tolerated set and leaves it out of the walk and the hash instead of failing), so a read ends with the volatile paths named and the next read follows them, never with a refusal that restarts the same read.
 * @see ./🧪️tests/🟦️.ts */
export async function settleInventoryRoundsV1<T>(ports:InventoryRoundsPortsV1<T>):Promise<{value:T|undefined;volatile:InventoryVolatileV1}>{
  const tolerated=new Set<string>(),dropped=new Set<string>(),owners=new Set<string>(),{limits}=ports;
  let previous=new Set<string>(),streak=0,sealing=false,lenient=false;
  for(let round=1;;round++){
    try{return {value:await ports.attempt(round,tolerated,lenient),volatile:{paths:[...tolerated],owners:[...owners]}};}
    catch(error){
      const {membership,paths}=ports.follow(error);
      if(ports.immutable===true){
        if(!membership||paths.length===0||paths.every(path=>dropped.has(path))||round>=2*limits.inventoryRounds)throw error;
        ports.check?.();
        const dirty=await ports.forget(paths);
        for(const path of paths)dropped.add(path);
        ports.dirty?.({round,paths,owners:dirty,streak:1});
        continue;
      }
      if(!membership&&paths.length===0)throw error;
      ports.check?.();
      if(lenient&&membership)throw error;
      if(paths.length===0&&round>=limits.repairRounds||round>=2*limits.inventoryRounds&&!(ports.lenient===true&&membership&&paths.length>0)){if(ports.orNothing&&membership)return {value:undefined,volatile:{paths:[...tolerated],owners:[...owners]}};throw error;}
      if(paths.length>0&&paths.every(path=>tolerated.has(path))){if(ports.orNothing&&membership)return {value:undefined,volatile:{paths:[...tolerated],owners:[...owners]}};throw error;}
      const early=ports.pinned===undefined?[]:paths.filter(ports.pinned),deferred=early.length>0?await ports.forget(early):[],dirty=[...deferred,...await ports.forget(paths.filter(path=>!early.includes(path)))],key=new Set(dirty.length>0?dirty:paths);
      for(const path of early)tolerated.add(path);
      for(const name of deferred)owners.add(name);
      streak=meets(key,previous)?streak+1:1;previous=key;
      if(sealing||streak>=limits.volatileRounds||round>=limits.inventoryRounds){
        sealing=true;
        for(const path of paths)tolerated.add(path);
        for(const name of dirty)owners.add(name);
      }
      if(round>=2*limits.inventoryRounds&&ports.lenient===true&&membership)lenient=true;
      ports.dirty?.({round,paths,owners:dirty,streak});
      await ports.pause?.(round,membership);
    }
  }
}


/** ⛓️ What a read does after a round of the owners that met a change of the tree: `follow` (the round budget is left: only the owners that read a moved path are observed again), `seal` (the budget is spent and an earlier round produced the graph: the plan is sealed on that snapshot, the rows that moved later are named, and the next read picks them up), `fail` (the budget is spent and no round produced a graph, so there is nothing to seal). The tree never stops moving, so a spent budget never ends in another round and never in a refusal while a snapshot exists.
 * @see ./🧪️tests/🟦️.ts */
export function followBoundV1(input:Readonly<{round:number;limit:number;sealable:boolean}>):"follow"|"seal"|"fail"{
  return input.round<input.limit?"follow":input.sealable?"seal":"fail";
}
