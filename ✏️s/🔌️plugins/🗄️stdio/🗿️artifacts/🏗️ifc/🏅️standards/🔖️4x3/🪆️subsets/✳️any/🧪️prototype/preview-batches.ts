/** 🧮 Preflight private parser records before any native batch is cloned. */
export class SnapshotBatchFallback extends Error {constructor(message:string){super(message);this.name="SnapshotBatchFallback"}}
type Budget={nodes:number;edges:number;chars:number};
export async function planSnapshotBatches(snapshot:{header:unknown;entities:unknown[]},limit:Budget,control:{signal?:AbortSignal;yieldEvery?:number;yieldControl?:(visited:number)=>Promise<void>;maxTotalNodes?:number;maxTotalVisits?:number;related?:unknown}={}):Promise<{batches:[number,number][];header:Budget;peak:Budget}>{
 for(const n of Object.values(limit))if(!Number.isSafeInteger(n)||n<1)throw new RangeError("budget");
 const seen=new WeakSet<object>();seen.add(snapshot);seen.add(snapshot.entities);let scanned=0,visited=0;
 function checkpoint():Promise<void>|undefined{if(++visited>(control.maxTotalVisits??4_000_000))throw new SnapshotBatchFallback("total visit budget");if(visited%(control.yieldEvery??4096)===0&&control.yieldControl)return control.yieldControl(visited).then(()=>control.signal?.throwIfAborted())}
 async function count(root:unknown):Promise<Budget>{const result={nodes:0,edges:0,chars:0},stack=[root];while(stack.length){control.signal?.throwIfAborted();const value=stack.pop();if(typeof value==="string"){result.chars+=value.length}else if(value&&typeof value==="object"){
  if(seen.has(value))throw new SnapshotBatchFallback("shared or cyclic object");seen.add(value);
  if(!Array.isArray(value)&&Object.getPrototypeOf(value)!==Object.prototype)throw new SnapshotBatchFallback("non-plain object");
  if(Array.isArray(value)&&value.length>limit.edges)throw new SnapshotBatchFallback("array too large");
  result.nodes++;if(++scanned>(control.maxTotalNodes??1_000_000))throw new SnapshotBatchFallback("total work budget");const keys=Object.keys(value);result.edges+=keys.length;
  if(keys.length>limit.edges)throw new SnapshotBatchFallback("record too large");
  for(const key of keys){result.chars+=key.length;stack.push((value as Record<string,unknown>)[key])}
 }else if(typeof value==="bigint"){if(value<-(1n<<63n)||value>(1n<<64n)-1n)throw new SnapshotBatchFallback("bigint range")}else if(value!==undefined&&value!==null&&typeof value!=="number"&&typeof value!=="boolean")throw new SnapshotBatchFallback("value type");
 if(result.nodes>limit.nodes||result.edges>limit.edges||result.chars>limit.chars)throw new SnapshotBatchFallback("record budget");
 {const pending=checkpoint();if(pending)await pending}
 }return result}
 const header=await count(snapshot.header),batches:[number,number][]=[],peak={nodes:header.nodes,edges:header.edges,chars:header.chars};let start=0,used={nodes:0,edges:0,chars:0};
 for(let i=0;i<snapshot.entities.length;i++){const size=await count(snapshot.entities[i]);if(used.nodes+size.nodes>limit.nodes||used.edges+size.edges>limit.edges||used.chars+size.chars>limit.chars){batches.push([start,i]);start=i;used={nodes:0,edges:0,chars:0}}used.nodes+=size.nodes;used.edges+=size.edges;used.chars+=size.chars;for(const k of ["nodes","edges","chars"] as const)peak[k]=Math.max(peak[k],used[k])}
 if(start<snapshot.entities.length)batches.push([start,snapshot.entities.length]);
 if(control.related!==undefined){const relatedSeen=new WeakSet<object>(),stack:unknown[]=[control.related];while(stack.length){control.signal?.throwIfAborted();const value=stack.pop();if(value&&typeof value==="object"){if(seen.has(value))throw new SnapshotBatchFallback("snapshot and geometry share an object");if(!relatedSeen.has(value)){relatedSeen.add(value);if(++scanned>(control.maxTotalNodes??1_000_000))throw new SnapshotBatchFallback("total work budget");if(!Array.isArray(value)&&Object.getPrototypeOf(value)!==Object.prototype)throw new SnapshotBatchFallback("related non-plain object");if(Array.isArray(value)&&value.length>limit.edges)throw new SnapshotBatchFallback("related array too large");const keys=Object.keys(value);if(keys.length>limit.edges)throw new SnapshotBatchFallback("related record too large");for(const key of keys)stack.push((value as Record<string,unknown>)[key])}}{const pending=checkpoint();if(pending)await pending}}}
 control.signal?.throwIfAborted();return{batches,header,peak};
}
