/** 🏷️ The names check of a change set, which needs no worker: every name that a member imports by a relative path, and every name a member stops offering and a file still imports from it (directly or through `export *`), must be among the exports of the target as the tree will be with the set. What was already lacking before the set holds nothing. Pure: the tree, the earlier texts and the search for importers are given.
 * @see ../🟦️.ts `runGateV1`
 * @see ../🧬️schema/🔣️.json `NamesFixture`
 * @see ../../../🧩️missing-half/🟦️.ts */
import {excludedPathV1,exportedNamesV1,missingHalvesV1,type MissingV1,type SourceFactsV1,type TreeViewV1} from "../../../🧩️missing-half/🟦️.ts";
import type {GroupProblemV1} from "../../🟦️.ts";

/** 👥️ Who imports one of the names from a path, and which files re-export that path whole. */
export type NamesImportersV1=Readonly<{importers:Readonly<Record<string,readonly string[]>>;barrels:readonly string[]}>;
/** 🔌️ The tree with the set, the text of a member before its edit (`null` when it did not exist, `undefined` when unknown) and the search for importers. */
export type NamesPortsV1=Readonly<{after:TreeViewV1;previous(path:string):string|null|undefined;importers(path:string,names:readonly string[],signal?:AbortSignal):Promise<NamesImportersV1>;facts:SourceFactsV1}>;

const SCRIPT=/\.(?:ts|tsx|mts|mjs|js)$/u;
const formsOf=(base:string):readonly string[]=>[base,`${base}.ts`,`${base}.tsx`,`${base}.js`,`${base}/index.ts`,`${base}/🟦️.ts`,...base.endsWith(".js")?[`${base.slice(0,-3)}.ts`]:[]];
const keysOf=(row:MissingV1):readonly string[]=>row.kind==="missing-export"?row.names.map(name=>JSON.stringify([row.importer,row.path,name])):formsOf(row.path).map(form=>JSON.stringify([row.importer,form]));

/** 🔎️ The imports the set breaks, one row per target and importer: `missing-export <names> <- <importer>` or `missing-file <- <importer>`. */
export async function namesCheckV1(members:readonly string[],ports:NamesPortsV1,signal?:AbortSignal):Promise<readonly GroupProblemV1[]>{
 const {after,facts}=ports,own=new Set(members),lacking=new Map<string,Set<string>>(),gone=new Set<string>();
 const before:TreeViewV1={text:path=>{if(!own.has(path))return after.text(path);const old=ports.previous(path);return old===undefined?after.text(path):old??undefined;}};
 const lacks=(path:string,importer:string,name:string):void=>{const key=JSON.stringify([path,importer]);(lacking.get(key)??lacking.set(key,new Set()).get(key)!).add(name);};
 const halves=(view:TreeViewV1):readonly MissingV1[]=>missingHalvesV1(members,view,facts).filter(row=>row.kind==="missing-file"||row.kind==="missing-export");
 const had=new Set(halves(before).flatMap(keysOf));
 for(const row of halves(after)){
  if(row.kind==="missing-file"){if(!had.has(JSON.stringify([row.importer,row.path])))gone.add(JSON.stringify([row.path,row.importer]));continue;}
  for(const name of row.names)if(!had.has(JSON.stringify([row.importer,row.path,name]))&&!had.has(JSON.stringify([row.importer,row.path])))lacks(row.path,row.importer,name);
 }
 const removed=(path:string,candidates?:readonly string[]):readonly string[]=>{
  const offered=candidates??[...exportedNamesV1(path,before,facts)??[]];
  if(!offered.length)return [];
  const now=after.text(path)===undefined?new Set<string>():exportedNamesV1(path,after,facts);
  return now===undefined?[]:offered.filter(name=>!now.has(name)).sort();
 };
 const queue=members.filter(path=>SCRIPT.test(path)).sort().map(path=>({path,names:removed(path)})),seen=new Set<string>();
 for(let target=queue.shift();target!==undefined;target=queue.shift()){
  if(!target.names.length||seen.has(target.path))continue;
  seen.add(target.path);
  signal?.throwIfAborted();
  const found=await ports.importers(target.path,target.names,signal);
  for(const[name,importers]of Object.entries(found.importers))for(const importer of importers)if(importer!==target.path&&!excludedPathV1(importer))lacks(target.path,importer,name);
  for(const barrel of [...found.barrels].sort())if(barrel!==target.path&&!excludedPathV1(barrel))queue.push({path:barrel,names:removed(barrel,target.names)});
 }
 return [
  ...[...lacking].map(([key,names])=>{const[path,importer]=JSON.parse(key) as [string,string];return{path,reason:`missing-export ${[...names].sort().join(",")} <- ${importer}`};}),
  ...[...gone].map(key=>{const[path,importer]=JSON.parse(key) as [string,string];return{path,reason:`missing-file <- ${importer}`};})
 ].sort((left,right)=>left.path<right.path?-1:left.path>right.path?1:left.reason<right.reason?-1:left.reason>right.reason?1:0);
}
