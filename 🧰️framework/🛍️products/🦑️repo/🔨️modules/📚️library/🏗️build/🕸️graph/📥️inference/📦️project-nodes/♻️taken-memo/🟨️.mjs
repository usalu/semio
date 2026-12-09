import schema from "./🧬️schema/🔣️.json" with { type: "json" };
import { refuseBuildV1 } from "../../../../📖️texts/🟦️.ts";
import{packRowListV1,sharedPackedRowStoreV1}from"../../../../🧠️memory/🗜️packed-rows/🟨️.mjs";

export const TAKEN_MEMO_POLICY_V1=Object.freeze({...schema.definitions.Policy.const});
const MEGABYTE=1048576,YIELD_OWNERS_V1=64;

/** 🧭️ Whether a row names one of `paths` or the listing of the directory a path lives in; the one rule by which a moved path finds the owners that read it (the owner facts memo of the loader and the taken memo of the owner loop evict by it). With a `scope` the rule is the finest one: a listing row matches only when `scope.listing.changed(directory)` says a member entry of that directory (name or type) differs from what the owners saw, never because a non-member file or the mtime of the directory moved, and a path the scope calls global (the taxonomy, the graph-member policy) matches every row.
 * @param {readonly string[]} paths
 * @param {import("./🟨️.d.mts").MovedScopeV1} [scope]
 * @see ../../../../📥️load/🟦️.ts `evictOwnerFactsReferencingV1`
 * @see ../../../../📥️load/🎯️moved-scope/🟦️.ts */
export function createPathRowMatcherV1(paths,scope){
 if(scope!==undefined&&paths.some(path=>scope.global(path)))return()=>true;
 const named=new Set(paths),candidates=new Set();
 for(const path of paths){candidates.add(path);candidates.add(path.slice(0,Math.max(path.lastIndexOf("/"),path.lastIndexOf("\\"))));}
 const listed=scope===undefined?candidates:new Set([...candidates].filter(directory=>scope.listing.changed(directory)));
 return row=>{const{kind,path}=row;return kind==="readdir"||kind==="readdirNames"?listed.has(path):named.has(path);};
}

/** ♻️ The owners one read took in this process, kept from one pass over the owners to the next: an owner is answered from here only while the key of its job is the same and every row its record consumed still holds, which is the question a full look answers by reading its stored record again; the rows are retained into the running capture exactly as a look retains them, so the final verification of the pass covers them.
 * A trusted entry (every survivor of a pass that ended complete, after the moved paths evicted theirs) is answered without verifying its rows again until `distrust()` (any pass that did not end complete, or an attempt that carries the memo over) clears the marks, the same rule as the trust set of the inventory.
 * The answer of an owner is kept as its JSON text, so a pass never shares a project object another pass may have changed.
 * Its rows are kept as numbers of the process-wide packed row store (`store`, never clearing, see the packed rows law): a replay makes the rows from the columns, so the memo holds no row object between two passes.
 * The bytes it keeps are bounded by the declared budget (see the schema): the owner kept longest ago leaves first.
 * @see ./🧪️tests/🟦️.ts */
export function createTakenMemoV1({holds,retain,policy=TAKEN_MEMO_POLICY_V1,store=sharedPackedRowStoreV1(),scope}){
 if(typeof holds!=="function"||typeof retain!=="function")throw refuseBuildV1("invalid","graph.row-verification-and-row-retention-ports-required");
 const entries=new Map(),counters={remembered:0,reused:0,evictedNamed:0,evictedChanged:0,evictedKey:0,evictedBudget:0,passes:0,trusted:0},budget=policy.maximumMegabytes*MEGABYTE;
 let retained=0,peak=0;
 const readRows=entry=>entry.list===undefined?entry.plain:entry.list.rows();
 const rowsOf=(entry,matches)=>entry.list===undefined?entry.plain.some(matches):entry.list.some((kind,path)=>matches({kind,path}));
 const drop=name=>{const entry=entries.get(name);if(entry===undefined)return false;retained-=entry.bytes;return entries.delete(name);};
 return Object.freeze({
  remember(name,{key,project,rows}){
   if(typeof key!=="string"||!Array.isArray(rows)||rows.length===0)return false;
   if(scope!==undefined)for(const{kind,path}of rows)if(kind==="readdir"||kind==="readdirNames")scope.listing.observe(path);
   const text=JSON.stringify(project),bytes=text.length+rows.length*policy.rowBytes;
   drop(name);
   if(bytes>budget){counters.evictedBudget++;return false;}
   const list=packRowListV1(store,rows);entries.set(name,{key,text,list,plain:list===undefined?rows:undefined,bytes,trusted:false});retained+=bytes;counters.remembered++;
   while(retained>budget){drop(entries.keys().next().value);counters.evictedBudget++;}
   if(retained>peak)peak=retained;
   return true;
  },
  evictReferencing(paths,{exact=false}={}){
   if(paths.length===0)return 0;
   const matches=createPathRowMatcherV1(paths,exact?undefined:scope);let evicted=0;
   for(const[name,entry]of[...entries])if(rowsOf(entry,matches)){drop(name);evicted++;}
   scope?.listing.advance();
   counters.evictedNamed+=evicted;return evicted;
  },
  countReferencing(paths){
   if(paths.length===0)return 0;
   const matches=createPathRowMatcherV1(paths,scope);let count=0;
   for(const entry of entries.values())if(rowsOf(entry,matches))count++;
   return count;
  },
  async replay(wanted,{signal}={}){
   counters.passes++;const reused=[];let visited=0;
   for(const{name,key}of wanted){
    const entry=entries.get(name);if(entry===undefined)continue;
    if(visited++%YIELD_OWNERS_V1===YIELD_OWNERS_V1-1){signal?.throwIfAborted();await new Promise(done=>setImmediate(done));}
    if(entry.key!==key){drop(name);counters.evictedKey++;continue;}
    if(entry.trusted)counters.trusted++;else if(!holds(readRows(entry))){drop(name);counters.evictedChanged++;continue;}
    const rows=readRows(entry);retain(rows);counters.reused++;reused.push({name,project:JSON.parse(entry.text),rows});
   }
   return reused;
  },
  trustSurvivors(){let marked=0;for(const entry of entries.values())if(!entry.trusted){entry.trusted=true;marked++;}return marked;},
  distrust(){let cleared=0;for(const entry of entries.values())if(entry.trusted){entry.trusted=false;cleared++;}return cleared;},
  forget(name){return drop(name);},
  clear(){entries.clear();retained=0;},
  get size(){return entries.size;},
  stats(){return{entries:entries.size,retainedBytes:retained,peakBytes:peak,budgetBytes:budget,...counters};},
 });
}

/** 📌️ Remembers a taken owner in the memo of the read BEFORE the retention of its record is released, then releases it: a machine under memory pressure releases every owner's retained observations the moment it is taken, so the memo that was filled afterwards found nothing to keep and every pass over the owners took all of them again (a 16 GB worker remembered 17 of 503 owners; the rows are references into the shared row pool, the cost is small).
 * @see ./🧪️tests/🧷️pressure/🟦️.ts */
export function keepTakenThenReleaseV1({memo,name,key,project,read,release}){
 if(memo!==undefined&&key!==undefined){const rows=read();if(rows!==undefined)memo.remember(name,{key,project,rows});}
 release?.();
}
