/** 🕰️ The taken-back check: before its expensive gates a landing compares every path of its stage with what the landings of the last days changed there, so that a stage brought up to date by its bases alone cannot silently take an earlier landing back. A landing leaves the bytes from before it (its rollback point, or the folder `<stage>-rollback-<date>` of a hand landing beside the stages); the bytes after it are the next record's before, the hand-landed stage's tree or the live file.
 * @see ../🧭️flow/🟦️.ts @see ../🟦️.ts `landRecordRollbackV1` */
import {existsSync,readdirSync,statSync} from "node:fs";
import {join} from "node:path";
import {landLiveTextV1} from "../📖️live-read/🟦️.ts";
import {landTextV1,type LandLanguageV1} from "../📖️texts/🟦️.ts";
import {readLandPolicyV1,type LandChangesetV1,type LandPolicyV1} from "../🟦️.ts";

/** 🧾️ What one landing did to one path: the text before it and, where it is known, after it (`null`: no file). */
export type LandLandedV1=Readonly<{landing:string;before:string|null;after?:string|null}>;
/** 🗂️ One path under judgement: the staged and the live text, and the landings that touched it, oldest first. */
export type LandTakenBackPathV1=Readonly<{path:string;staged:string|null;live:string|null;records:readonly LandLandedV1[]}>;
/** 🔎️ What a stage does to one landing: it takes it back (removed lines return and added ones lack) or it only changes added lines. */
export type LandTakenBackV1=Readonly<{path:string;landing:string;kind:"taken-back"|"extended";back:readonly string[];missing:readonly string[]}>;

const WORD=/[\p{L}\p{N}_]/u;

/** ⚖️ The pure rule over the judged paths; a line counts when it holds a word and at least `leastCharacters` characters. */
export function landTakenBackV1(paths:readonly LandTakenBackPathV1[],leastCharacters:number):readonly LandTakenBackV1[]{
 const lines=(text:string|null):readonly string[]=>text===null?[]:text.split("\n").filter(line=>line.trim().length>=leastCharacters&&WORD.test(line));
 return paths.flatMap(({path,staged,live,records})=>{
  const mine=new Set(lines(staged)),now=new Set(lines(live));
  return records.flatMap((record,index):LandTakenBackV1[]=>{
   const after=record.after!==undefined?record.after:index+1<records.length?records[index+1]!.before:live,before=lines(record.before),then=lines(after),was=new Set(before),became=new Set(then);
   const back=before.filter(line=>!became.has(line)&&!now.has(line)&&mine.has(line)),missing=then.filter(line=>!was.has(line)&&now.has(line)&&!mine.has(line));
   return missing.length===0?[]:[{path,landing:record.landing,kind:back.length?"taken-back" as const:"extended" as const,back:[...new Set(back)].sort(),missing:[...new Set(missing)].sort()}];
  });
 });
}

const text=(file:string):string|null=>{try{return landLiveTextV1(file);}catch{return null;}};
const json=<T>(file:string):T|undefined=>{const found=text(file);if(found===null)return undefined;try{return JSON.parse(found) as T;}catch{return undefined;}};
const entries=(folder:string):readonly string[]=>{try{return readdirSync(folder);}catch{return [];}};
type Timed=LandLandedV1&Readonly<{path:string;atMs:number}>;

/** 📚️ The records since `sinceMs` for the given paths: the rollback points of `repo land` (a rolled-back landing and its rollback leave nothing) and the hand landings beside the stages. */
export function landTakenBackRecordsV1(input:Readonly<{cacheDirectory:string;stages?:string;sinceMs:number;paths:ReadonlySet<string>}>):ReadonlyMap<string,readonly LandLandedV1[]>{
 const found:Timed[]=[],root=join(input.cacheDirectory,"rollback");
 const points=entries(root).flatMap(name=>{const point=json<{id:string;atMs:number;entries:readonly {path:string;op:string}[]}>(join(root,name,"rollback.json"));return point&&point.atMs>=input.sinceMs?[{name,...point}]:[];});
 const reverted=points.filter(point=>point.name.startsWith("rollback-")).map(point=>point.name.slice("rollback-".length).replace(/-\d{8}T\d{6}-[0-9a-f]{6}$/u,""));
 for(const point of points){
  if(point.name.startsWith("rollback-")||reverted.some(id=>point.name.startsWith(id)))continue;
  for(const entry of point.entries)if(input.paths.has(entry.path))found.push({path:entry.path,landing:point.name,atMs:point.atMs,before:text(join(root,point.name,"before",entry.path))});
 }
 for(const folder of input.stages===undefined?[]:entries(input.stages)){
  const at=folder.indexOf("-rollback-");if(at<0)continue;
  const stage=join(input.stages!,folder.slice(0,at)),meta=json<{bases:Record<string,string|null>;deletes?:readonly string[]}>(join(stage,"stage.json"));
  if(meta===undefined)continue;
  const atMs=statSync(join(input.stages!,folder)).mtimeMs;if(atMs<input.sinceMs)continue;
  const deleted=new Set(meta.deletes??[]);
  for(const path of new Set([...Object.keys(meta.bases),...deleted]))if(input.paths.has(path)){
   const kept=join(input.stages!,folder,path);
   if(existsSync(kept)||meta.bases[path]===null)found.push({path,landing:folder.slice(0,at),atMs,before:text(kept),after:deleted.has(path)?null:text(join(stage,"tree",path))});
  }
 }
 const byPath=new Map<string,LandLandedV1[]>();
 for(const {path,atMs:_atMs,...record} of found.sort((left,right)=>left.atMs-right.atMs))byPath.set(path,[...byPath.get(path)??[],record]);
 return byPath;
}

const shown=(line:string|undefined):string=>(line??"").trim().slice(0,120);

/** 🏭️ The paths the repository generates: those at or below an output root of a generator contract, and those `also` names (exact, or `**\/name` at any depth). */
export function landGeneratedPathsV1(paths:readonly string[],contracts:Readonly<Record<string,Readonly<{outputRoots:readonly Readonly<{path:string}>[]}>>>,also:readonly string[]):readonly string[]{
 const roots=Object.values(contracts).flatMap(contract=>contract.outputRoots.map(root=>root.path));
 return paths.filter(path=>roots.some(root=>path===root||path.startsWith(root+"/"))||also.some(pattern=>path===pattern||pattern.startsWith("**/")&&path.endsWith(pattern.slice(2))));
}

/** 🚦️ Judges a changeset: says every changed landed line, and returns the lines that refuse it; empty when nothing is taken back without a reason in `stage.json`. */
export async function landTakenBackGateV1(input:Readonly<{root:string;changeset:LandChangesetV1;stages?:string;cacheDirectory:string;now:number;language:LandLanguageV1;notice:(line:string)=>void;limits?:LandPolicyV1}>):Promise<readonly string[]>{
 const {root,changeset,language,notice}=input,rules=(input.limits??readLandPolicyV1()).takenBack,staged=changeset.entries.map(entry=>entry.path);
 const contracts=json<Record<string,Parameters<typeof landGeneratedPathsV1>[1]>>(join(root,rules.generated.contracts))?.[rules.generated.member],generated=new Set(contracts===undefined?[]:landGeneratedPathsV1(staged,contracts,rules.generated.also)),wanted=new Set(staged.filter(path=>!generated.has(path)));
 if(generated.size)notice(landTextV1(language,"taken-back.generated",{count:generated.size,files:[...generated].slice(0,5).join(", ")+(generated.size>5?", …":"")}));
 const records=landTakenBackRecordsV1({cacheDirectory:input.cacheDirectory,...input.stages===undefined?{}:{stages:input.stages},sinceMs:input.now-rules.days*86_400_000,paths:wanted});
 const paths=changeset.entries.flatMap(entry=>{const history=records.get(entry.path);if(!history)return [];const staged=changeset.bytes.get(entry.path);return [{path:entry.path,staged:entry.op==="delete"||staged===undefined?null:Buffer.from(staged).toString("utf8"),live:text(join(root,entry.path)),records:history}];});
 const reasons=new Map((changeset.stage.takesBack??[]).map(row=>[row.path,row.reason])),refused:string[]=[];
 for(const finding of landTakenBackV1(paths,rules.leastCharacters)){
  const {path,landing}=finding,lost=shown(finding.missing[0]),missing=finding.missing.length,reason=reasons.get(path);
  if(finding.kind==="extended")notice(landTextV1(language,"taken-back.extended",{path,landing,missing,lost}));
  else if(reason!==undefined)notice(landTextV1(language,"taken-back.declared",{path,landing,reason}));
  else refused.push(landTextV1(language,"taken-back.refused",{path,landing,missing,lost,back:finding.back.length,example:shown(finding.back[0])}));
 }
 for(const line of refused)notice(line);
 return refused.length?[...refused,landTextV1(language,"taken-back.help",{count:refused.length})]:[];
}
