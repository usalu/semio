/** 📮️ The courier for new files that never leave a worker: the worker names them and keeps the author's newest bytes, the hub creates them on live, never over anything. Everything here is pure: what may travel, what the hub says about a row, what the worker does when a publication arrives, and the limits.
 * @see ./🧬️schema/🔣️.json
 * @see ./👷️worker/🟦️.ts
 * @see ./🗄️hub/🟦️.ts */
import {excludedPathV1,resolveReferenceV1} from "../../🧩️missing-half/🟦️.ts";
import {compileIgnoreV1,sharedV1,type FleetIgnoreV1} from "../../🚧️boundary/🟦️.ts";
import schema from "./🧬️schema/🔣️.json";
import texts from "./📖️texts/🔣️.json";

export const COURIER_POLICY_V1=Object.freeze(schema.definitions.Policy.const);

export type CourierSwitchV1=Readonly<{mode:"off"|"observe"|"take";maximumGroupFiles:number;maximumGroupBytes:number}>;
export type CourierRowV1=Readonly<{path:string;sha256:string;bytes:number;modifiedMs:number;announcedMs:number}>;
export type AnnouncementV1=Readonly<{version:1;origin:string;atMs:number;rows:readonly CourierRowV1[];leftOut:number;refersTo?:readonly string[]}>;
export type CourierPutV1=Readonly<{origin:string;operation:"put"|"delete"|"link";sha256:string|null}>;
/** 📒️ The fleet journals: `complete` false means that nothing may be concluded from a path not being named. */
export type CourierJournalV1=Readonly<{refresh(signal?:AbortSignal):Promise<Readonly<{complete:boolean}>>;history(path:string):readonly CourierPutV1[]}>;
export type CourierRefusalV1="not-shared"|"credential"|"too-large";
export type CourierElsewhereV1=Readonly<{machine:string;state:"same"|"other"|"absent"|"unreachable"|"unknown"|"excused";sha256?:string;why?:CourierExcuseV1|"refuses-the-file"}>;
export type CourierExcuseV1="retired"|"never-enrolled"|"silent";
export type CourierVerdictV1="take"|"known"|"exists"|"rival"|"replayed"|"stale"|"wait"|"unreachable"|"refused";
export type CourierSayV1=(line:Readonly<{en:string;de:string}>)=>void;

/** 🗣️ One text of the courier with its placeholders filled, in English and German. */
export function courierTextV1(key:keyof typeof texts,values:Readonly<Record<string,string|number>>={}):Readonly<{en:string;de:string}>{
 const fill=(text:string):string=>text.replace(/\{(\w+)\}/gu,(_,name:string)=>String(values[name]??`{${name}}`));
 return {en:fill(texts[key].en),de:fill(texts[key].de)};
}

const CREDENTIAL_NAMES=new RegExp(COURIER_POLICY_V1.credentialNames,"iu"),CREDENTIAL_CONTENT=new RegExp(COURIER_POLICY_V1.credentialContent,"u");
let compiled:Readonly<{text:string;ignore:FleetIgnoreV1}>|undefined;

/** 🚫️ Why a file may not travel: what the replica would not share (its own rules, by the root ignore file), what only ever stays here, and what looks like credentials. */
export function courierRefusalV1(path:string,content:Uint8Array|undefined,ignoreText:string,bytes:number=content?.length??0):CourierRefusalV1|undefined{
 if(compiled?.text!==ignoreText)compiled={text:ignoreText,ignore:compileIgnoreV1(ignoreText)};
 const parts=path.split("/");
 if(parts.some(part=>part===""||part==="."||part===".."||part===".git"||part===".cache")||path.includes("\\")||path.includes("\n")||excludedPathV1(path,COURIER_POLICY_V1.excludedSegments)||!sharedV1(path,false,compiled.ignore))return "not-shared";
 if(CREDENTIAL_NAMES.test(parts.at(-1)!)||content!==undefined&&CREDENTIAL_CONTENT.test(Buffer.from(content).toString("latin1")))return "credential";
 return bytes>COURIER_POLICY_V1.maximumFileBytes?"too-large":undefined;
}

/** 🪦️ Why a machine that cannot be asked does not hold a file back: it is retired, never enrolled in the mesh, or has not attested for more than the silent time. */
export function courierExcuseV1(machine:Readonly<{enrolled:boolean;retired:boolean;attestedMs:number|undefined}>,nowMs:number):CourierExcuseV1|undefined{
 if(machine.retired)return "retired";
 if(!machine.enrolled)return "never-enrolled";
 return machine.attestedMs!==undefined&&nowMs-machine.attestedMs>COURIER_POLICY_V1.silentMilliseconds?"silent":undefined;
}

/** 🕸️ Asks one machine about paths: all at once (`chunk` a question), then in fifths, then one by one. A reply counts only for the paths of its question, so a damaged path is asked again and never reads as a missing file. */
export async function courierAskV1<R extends Readonly<{path:string}>>(paths:readonly string[],call:(part:readonly string[])=>Promise<readonly R[]|undefined>,chunk:number=COURIER_POLICY_V1.meshPaths):Promise<ReadonlyMap<string,R>>{
 const answers=new Map<string,R>();
 let left=[...paths];
 for(const size of[chunk,Math.min(chunk,Math.max(1,Math.ceil(paths.length/5))),1]){
  for(let at=0;at<left.length;at+=size){
   const part=left.slice(at,at+size),asked=new Set(part);
   for(const row of await call(part)??[])if(asked.has(row.path))answers.set(row.path,row);
  }
  left=left.filter(path=>!answers.has(path));
  if(left.length===0)break;
 }
 return answers;
}

/** 📂️ What a machine that refuses files really lacks, by listing folders: `list` answers the names of each folder it can list. A path is absent when the nearest listed folder above it lacks its next part, present when its own folder names it, and unknown when no folder says so. A listing with a damaged name is none. */
export async function courierAbsenceV1(paths:readonly string[],list:(folders:readonly string[])=>Promise<ReadonlyMap<string,readonly string[]>>):Promise<ReadonlyMap<string,"absent"|"present"|"unknown">>{
 const found=new Map<string,"absent"|"present"|"unknown">(),listed=new Map<string,readonly string[]|undefined>(),plain=(name:string):string=>name.normalize("NFC").toLowerCase();
 let open=paths.map(path=>{const parts=path.split("/");return{path,parts,depth:parts.length-1};});
 while(open.length>0){
  const folders=[...new Set(open.map(row=>row.parts.slice(0,row.depth).join("/")))].filter(folder=>!listed.has(folder));
  const answer=folders.length===0?new Map<string,readonly string[]>():await list(folders);
  for(const folder of folders){const names=answer.get(folder);listed.set(folder,names?.some(name=>name.includes("\uFFFD"))?undefined:names);}
  open=open.flatMap(row=>{
   const names=listed.get(row.parts.slice(0,row.depth).join("/"));
   if(names===undefined){if(row.depth>0)return [{...row,depth:row.depth-1}];found.set(row.path,"unknown");return [];}
   const next=plain(row.parts[row.depth]!);
   found.set(row.path,!names.some(name=>plain(name)===next)?"absent":row.depth===row.parts.length-1?"present":"unknown");
   return [];
  });
 }
 return found;
}

/** ⏳️ Counts the turns without an answer (`silent`, by machine and row) and says which machines to name now: those with rows that stayed open `blockedTurns` turns, each at most once in `blockedLineMilliseconds`. */
export function courierBlockedV1(silent:Map<string,number>,said:Map<string,number>,unanswered:ReadonlyMap<string,readonly string[]>,nowMs:number):readonly Readonly<{machine:string;count:number}>[]{
 const open=new Set([...unanswered].flatMap(([machine,rows])=>rows.map(row=>`${machine}\0${row}`)));
 for(const key of [...silent.keys()])if(!open.has(key))silent.delete(key);
 for(const key of open)silent.set(key,(silent.get(key)??0)+1);
 return [...unanswered.keys()].sort().flatMap(machine=>{
  const count=[...silent].filter(([key,turns])=>key.startsWith(`${machine}\0`)&&turns>=COURIER_POLICY_V1.blockedTurns).length;
  if(count===0||nowMs-(said.get(machine)??-Infinity)<COURIER_POLICY_V1.blockedLineMilliseconds)return [];
  said.set(machine,nowMs);
  return [{machine,count}];
 });
}

/** ⚖️ What the hub says about one announced row. `committed` is what git answered about deletion and these bytes, `undefined` without a complete answer. */
export function courierVerdictV1(row:Readonly<{sha256:string;live:string|null;history:readonly Pick<CourierPutV1,"operation">[];rival:boolean;committed:boolean|undefined;ageMs:number;complete:boolean;elsewhere:readonly CourierElsewhereV1[];refused?:CourierRefusalV1}>):CourierVerdictV1{
 const has=(state:CourierElsewhereV1["state"]):boolean=>row.elsewhere.some(other=>other.state===state);
 if(row.refused!==undefined)return "refused";
 if(row.committed===true||row.history.some(put=>put.operation==="delete"))return "replayed";
 if(row.history.length>0||row.live===row.sha256)return "known";
 if(row.live!==null)return "exists";
 if(row.rival||has("other"))return "rival";
 if(row.ageMs>COURIER_POLICY_V1.staleMilliseconds)return "stale";
 if(!row.complete||row.committed===undefined||has("unknown"))return "wait";
 return has("unreachable")?"unreachable":"take";
}

export type CourierArrivalV1="wait"|"keep"|"restore"|"settled"|"report";
/** 📬️ What the worker does with a path it announced: `live` is what the file holds now, `latest` the author's newest bytes it kept, `head` the newest journal put of the path, `settledMs` how long an arrival without an edit has stayed. */
export function courierArrivalV1(at:Readonly<{origin:string;live:string|null;announced:readonly string[];latest:string|null;head:Pick<CourierPutV1,"origin"|"sha256">|undefined;settledMs:number}>):CourierArrivalV1{
 const{live,latest,head,announced,origin}=at,changed=live!==latest?"keep":"wait";
 if(head===undefined)return changed;
 if(head.origin===origin?head.sha256===live:head.sha256===latest&&!announced.includes(latest!))return "settled";
 if(head.sha256===null||!announced.includes(head.sha256))return "report";
 if(live!==head.sha256)return changed;
 if(latest===null)return "report";
 if(latest!==head.sha256)return "restore";
 return at.settledMs>=COURIER_POLICY_V1.settleMilliseconds?"settled":"wait";
}

/** 🧮️ Which of the groups, in their order, one round may create: at most `maximumPerRound` files and `maximumPerMachine` of one machine. A group goes whole; one that is alone above a limit goes in a round of its own. */
export function courierLimitV1<T extends Readonly<{origin:string}>>(groups:readonly (readonly T[])[]):readonly (readonly T[])[]{
 const{maximumPerRound,maximumPerMachine}=COURIER_POLICY_V1,of=new Map<string,number>(),chosen:(readonly T[])[]=[];
 let total=0;
 for(const group of groups){
  if(group.length===0)continue;
  const origin=group[0]!.origin,used=of.get(origin)??0;
  if(total>0&&total+group.length>maximumPerRound||used>0&&used+group.length>maximumPerMachine)continue;
  chosen.push(group);total+=group.length;of.set(origin,used+group.length);
 }
 return chosen;
}

export type CourierVersionV1=Readonly<{machine:string;sha256:string}>;
/** 🧭️ The version to propose where several exist: the one held by the machines that published an importer of the path on live; none when they hold none or different ones. Nothing is created on a proposal. */
export function courierProposalV1(versions:readonly CourierVersionV1[],publishers:readonly string[]):CourierVersionV1|undefined{
 const held=versions.filter(version=>publishers.includes(version.machine));
 return new Set(held.map(version=>version.sha256)).size===1?held[0]:undefined;
}

/** 📦️ Why a new manifest may not be created yet: what it names by `members` or `path` is not here (`here`: live or coming with it), or it cannot be told (a glob, a path out of the tree). */
export function courierManifestV1(path:string,text:string,here:(path:string)=>boolean):string|undefined{
 let manifest:Record<string,any>;
 try{manifest=Bun.TOML.parse(text) as Record<string,any>;}catch{return "undecidable: not readable";}
 const tables=[manifest,manifest.workspace,...Object.values(manifest.target??{}),...Object.values(manifest.patch??{}).map(rows=>({dependencies:rows}))].flatMap((owner:any)=>[owner?.dependencies,owner?.["dev-dependencies"],owner?.["build-dependencies"]]);
 const named=[...(manifest.workspace?.members??[]) as string[],...tables.flatMap(table=>Object.values(table??{})).flatMap((row:any)=>typeof row?.path==="string"?[row.path as string]:[])];
 for(const name of named){
  if(name.includes("*"))return `undecidable: glob ${name}`;
  const target=resolveReferenceV1(path,`${name}/Cargo.toml`);
  if(target===undefined)return `undecidable: ${name} leaves the tree`;
  if(!here(target))return `names ${target}, which is not here`;
 }
 return undefined;
}
