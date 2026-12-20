import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🪟️ The numbers of the window, as authored in `./🧬️schema/🔣️.json`. */
export const FLEET_NONCE_WINDOW_POLICY_V1=Object.freeze({...schema.definitions.Policy.const});

/** 🪟️ The answer for one nonce: `fresh` (remembered now), `replay` (seen inside the window) or `full` (the table holds `maximumNonces` that have not expired). */
export type FleetNonceVerdictV1="fresh"|"replay"|"full";

/** 🪟️ A window of seen nonces whose entries live `lifetimeMilliseconds` (to the end of their bucket) and expire bucket by bucket.
 * @see ./🧪️tests/🐍️.py */
export interface FleetNonceWindowV1{
 admit(key:string,now:number):FleetNonceVerdictV1;
 readonly size:number;
}

/** 🪟️ Creates a window: `admit` drops the buckets whose end has passed, answers `replay` for a key it holds, `full` when `maximumNonces` are held and otherwise remembers the key in the bucket of `now + lifetimeMilliseconds`. */
export function createFleetNonceWindowV1(options:Readonly<{lifetimeMilliseconds:number;maximumNonces?:number;bucketMilliseconds?:number}>):FleetNonceWindowV1{
 const width=options.bucketMilliseconds??FLEET_NONCE_WINDOW_POLICY_V1.bucketMilliseconds,limit=options.maximumNonces??FLEET_NONCE_WINDOW_POLICY_V1.maximumNonces;
 const held=new Set<string>(),buckets:{index:number;keys:string[]}[]=[];let head=0;
 const expire=(now:number):void=>{
  while(head<buckets.length&&(buckets[head]!.index+1)*width<=now){for(const key of buckets[head]!.keys)held.delete(key);head++;}
  if(head>1024&&head*2>buckets.length){buckets.splice(0,head);head=0;}
 };
 return Object.freeze({
  admit(key:string,now:number):FleetNonceVerdictV1{
   expire(now);
   if(held.has(key))return "replay";
   if(held.size>=limit)return "full";
   const index=Math.floor((now+options.lifetimeMilliseconds)/width),last=buckets[buckets.length-1];
   if(last!==undefined&&last.index===index)last.keys.push(key);else buckets.push({index,keys:[key]});
   held.add(key);
   return "fresh";
  },
  get size():number{return held.size;},
 });
}
