/** 🗂️ The manifest list of a checkout without a walk: kept in the machine cache with a cursor of the change journal and brought up to date by the rows since then; the list of an overlay is derived from the live one.
 * @see ../🧭️ownership/🟦️.ts `rustReadCratesV1` @see ../../🏡️resident/📜️journal/🟦️.ts */
import {existsSync,lstatSync,mkdirSync,readFileSync,renameSync,writeFileSync} from "node:fs";
import {dirname,join,posix} from "node:path";
import type {ChangeJournalClientV1} from "../../../../../../../🔨️modules/📁️filesystem/🧾️observation/📜️changes/🧭️client/🟦️.ts";
import type {ChangeCursorV1,ChangeRowV1} from "../../../../../../../🔨️modules/📁️filesystem/🧾️observation/📜️changes/🟦️.ts";
import type {ChangeCoverageV1} from "../../../../../../../🔨️modules/📁️filesystem/🧾️observation/📜️changes/coverage.ts";
import {rustFindManifestStepsV1,rustFindManifestsV1} from "../🧭️ownership/🟦️.ts";
import {drainYieldingV1} from "../../⏯️steps/🟦️.ts";
import policy from "../🔣️.json" with {type:"json"};

type LimitsV1=Parameters<typeof rustFindManifestsV1>[1]&object;
type IndexV1=Readonly<{version:1;rules:string;cursor:ChangeCursorV1;manifests:readonly string[]}>;

/** ⏱️ Says what a long step does: the returned tick calls `say` with the seconds spent and its own values, at most once per `every` milliseconds and never before the first has passed. */
export function rustSlowStepV1<Values extends readonly unknown[]>(say:(seconds:number,...values:Values)=>void,now:()=>number=Date.now,every=10000):(...values:Values)=>void{
 const begin=now();let last=begin;
 return (...values)=>{const at=now();if(at-last<every)return;last=at;say(Math.round((at-begin)/1000),...values);};
}

/** 🩹️ Applies journal rows to a manifest list: a written manifest is added, a gone one removed, and a folder that appeared, moved or went is walked again. */
export function rustApplyManifestRowsV1(root:string,manifests:ReadonlySet<string>,rows:readonly ChangeRowV1[],limits:LimitsV1=policy):ReadonlySet<string>{
 const next=new Set(manifests),excluded=new Set(limits.excludedSegments);
 const drop=(folder:string):void=>{for(const path of next)if(path.startsWith(folder+"/"))next.delete(path);};
 const walk=(folder:string):void=>{if(lstatSync(join(root,folder),{throwIfNoEntry:false})?.isDirectory())for(const path of rustFindManifestsV1(root,limits,folder))next.add(path);};
 for(const [kind,folder,path] of rows){
  if(path.split("/").some(part=>excluded.has(part))||folder===1&&kind==="m")continue;
  if(folder===0&&posix.basename(path)===limits.manifestName){if(existsSync(join(root,path)))next.add(path);else next.delete(path);}
  else if(kind!=="m"){drop(path);walk(path);}
 }
 return next;
}

/** 📇️ The manifests of a checkout: the kept list plus the journal rows since its cursor, else one walk that writes the list (a journal that cannot vouch leaves nothing behind). Git is never a source, so an untracked package counts. A folder the journal excludes is never reported: those the walk enters are walked again every time, the others (`node_modules`, `target`, `.venv`, `__pycache__`) the walk skips too. A listed manifest that is gone is dropped. So the result equals a walk. */
export async function rustManifestIndexV1(input:Readonly<{root:string;file:string;journal:ChangeJournalClientV1;coverage:ChangeCoverageV1;limits?:LimitsV1;signal?:AbortSignal;tick?:(folders:number)=>void}>):Promise<Readonly<{manifests:readonly string[];walked:boolean}>>{
 const {root,file,journal,coverage,signal}=input,limits=input.limits??policy,excluded=new Set(limits.excludedSegments);
 const rules=JSON.stringify([limits.roots,limits.excludedSegments,limits.manifestName,coverage]);
 const unseen=(path:string):boolean=>coverage.rooted.some(folder=>path===folder||path.startsWith(folder+"/"))||path.split("/").some(part=>coverage.names.includes(part));
 const blind=coverage.rooted.filter(folder=>!folder.split("/").some(part=>excluded.has(part)));
 const whole=(seen:Iterable<string>):readonly string[]=>[...new Set([...[...seen].filter(path=>existsSync(join(root,path))),...blind.flatMap(folder=>lstatSync(join(root,folder),{throwIfNoEntry:false})?.isDirectory()?rustFindManifestsV1(root,limits,folder):[])])].sort();
 const save=(cursor:ChangeCursorV1,manifests:Iterable<string>):void=>{
  mkdirSync(dirname(file),{recursive:true});
  const temporary=file+"."+process.pid+".tmp",value:IndexV1={version:1,rules,cursor,manifests:[...manifests].filter(path=>!unseen(path)).sort()};
  writeFileSync(temporary,JSON.stringify(value));renameSync(temporary,file);
 };
 const quiet=()=>{signal?.throwIfAborted();return undefined;};
 let kept:IndexV1|undefined;
 try{const value=JSON.parse(readFileSync(file,"utf8")) as IndexV1;if(value.version===1&&value.rules===rules&&Array.isArray(value.manifests))kept=value;}catch{}
 if(kept!==undefined){
  const answer=await journal.sinceCovered?.(kept.cursor,[""],coverage,signal).catch(quiet);
  if(answer?.exact){
   const manifests=whole(rustApplyManifestRowsV1(root,new Set(kept.manifests),answer.rows,limits));
   save(answer.cursor,manifests);
   return {manifests,walked:false};
  }
 }
 const cursor=await journal.cursorCovered?.([""],coverage,signal).catch(quiet);
 const found=await drainYieldingV1(rustFindManifestStepsV1(root,limits,"",input.tick),signal);
 if(cursor!==undefined&&!("exact" in cursor))save(cursor,found);
 return {manifests:[...found].sort(),walked:true};
}

/** 🪟️ The manifests of an overlay: the live ones and the staged ones without the deleted ones, each present in the overlay. */
export function rustOverlayManifestsV1(live:readonly string[],overlay:string,entries:readonly Readonly<{path:string;op:"write"|"delete"}>[],limits:LimitsV1=policy):readonly string[]{
 const deleted=new Set(entries.filter(entry=>entry.op==="delete").map(entry=>entry.path)),written=entries.filter(entry=>entry.op==="write"&&posix.basename(entry.path)===limits.manifestName).map(entry=>entry.path);
 return [...new Set([...live,...written])].filter(path=>!deleted.has(path)&&existsSync(join(overlay,path))).sort();
}
