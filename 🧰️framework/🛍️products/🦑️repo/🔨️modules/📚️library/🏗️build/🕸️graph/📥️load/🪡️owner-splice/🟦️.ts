import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🪡️ What one key observed: its fact and the keys it read. */
export type SpliceObservationV1=Readonly<{fact:string;children:readonly string[]}>;
/** 🪡️ The prior walk of an owner: row facts and the keys each row read. */
export type SplicePriorV1=Readonly<{rows:ReadonlyMap<string,string>;edges:ReadonlyMap<string,readonly string[]>}>;
/** 🪡️ The rows and edges of a walk, how many keys it observed, and whether the prior was spliced or walked in full. */
export type SpliceResultV1=Readonly<{kind:"spliced"|"full";rows:Map<string,string>;edges:Map<string,readonly string[]>;observed:number}>;

const limits=schema.$defs.Limits.const;

/** 🚶️ The full walk: every key the roots reach is observed once; a vanished key (undefined) has no row and its parent keeps the edge.
 * @see ./🧪️tests/🟦️.ts */
export function walkOwnerFullV1(roots:readonly string[],observe:(key:string)=>SpliceObservationV1|undefined,observed=0):SpliceResultV1{
 const rows=new Map<string,string>(),edges=new Map<string,readonly string[]>(),seen=new Set<string>(),work=[...roots];
 let count=observed;
 for(let key=work.shift();key!==undefined;key=work.shift()){
  if(seen.has(key))continue;
  seen.add(key);count++;
  const found=observe(key);
  if(found===undefined)continue;
  rows.set(key,found.fact);edges.set(key,found.children);
  for(const child of found.children)work.push(child);
 }
 return {kind:"full",rows,edges,observed:count};
}

/** 🪡️ Splices the stale keys of an owner into its prior walk: the walk follows the prior edges and observes only a stale key or a key without a prior row that the roots still reach (an unreachable key is never observed, so what no root reaches any more is dropped), so the cost is the changed inputs and not the owner; the rows equal a full walk. Whatever cannot be proven from the prior (a row without edges, a stale key that was never a row) is walked in full, which stays correct.
 * @see ./🧬️schema/🔣️.json
 * @see ./🧪️tests/🟦️.ts */
export function spliceOwnerRowsV1(input:{readonly roots:readonly string[];readonly prior:SplicePriorV1;readonly stale:ReadonlySet<string>;readonly observe:(key:string)=>SpliceObservationV1|undefined}):SpliceResultV1{
 const {prior,stale,roots,observe}=input;
 if([...prior.rows.keys()].some(key=>!prior.edges.has(key))||[...stale].some(key=>!prior.rows.has(key)))return walkOwnerFullV1(roots,observe);
 const rows=new Map<string,string>(),edges=new Map<string,readonly string[]>(),seen=new Set<string>(),work=[...roots];
 let observed=0;
 for(let key=work.shift();key!==undefined;key=work.shift()){
  if(seen.has(key))continue;
  seen.add(key);
  let children:readonly string[];
  if(prior.rows.has(key)&&!stale.has(key)){rows.set(key,prior.rows.get(key)!);children=prior.edges.get(key)!;}
  else{
   observed++;
   const found=observe(key);
   if(found===undefined)continue;
   rows.set(key,found.fact);children=found.children;
  }
  edges.set(key,children);
  for(const child of children)work.push(child);
 }
 return {kind:"spliced",rows,edges,observed};
}

/** 📏️ The memory a splice is booked at: the fixed floor plus the changed keys times the row bytes times the addition factor (keys the changed ones newly reach), never above the full walk's booking; a full walk is booked in full.
 * @see ./🧬️schema/🔣️.json */
export function bookSpliceMegabytesV1(changed:number,fullMegabytes:number):number{
 return Math.min(fullMegabytes,limits.fixedMegabytes+Math.ceil(changed*limits.rowBytes*limits.additionFactor/1048576));
}
