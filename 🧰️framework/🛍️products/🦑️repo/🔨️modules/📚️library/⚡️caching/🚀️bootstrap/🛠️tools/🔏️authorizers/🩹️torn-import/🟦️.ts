import tornContract from"./🔣️.json"with{type:"json"};
const contract=JSON.parse(JSON.stringify(tornContract))as typeof tornContract;
/** 🩹️ Why a spot of the live tree was promoted around instead of through. */
export type TornReasonV1=(typeof contract.reasons)[number];
/** 🕳️ One recorded hole: the thing that could not be read (`path`, a file or a package specifier), the file that imports it and why the capture went around it. */
export type TornHoleV1=Readonly<{path:string;importer:string|null;reason:TornReasonV1}>;
/** 🧭️ The memory of one capture across its restarts: importers that fall back to their last proven bytes and importers that leave the closure because they are new and cannot be completed. */
export interface TornStateV1{readonly forced:Set<string>;readonly excluded:Set<string>;readonly cause:Map<string,string>}
/** 🆕️ Starts a capture without any torn spot. */
export const tornStateV1=():TornStateV1=>({forced:new Set(),excluded:new Set(),cause:new Map()});
/** ⏱️ Whether the state already changed what the next walk reads, so the memo of an intact tree must not serve it. */
export const tornActiveV1=(state:TornStateV1|undefined):boolean=>state!==undefined&&(state.forced.size>0||state.excluded.size>0);
/** 🧮️ Decides what a capture does when `path` (imported by `importer`, `null` for the entry) cannot be read: `proven` reads the last proven bytes of the file itself; `restart` walks again with the importer held at its proven bytes (or removed from the closure when it has none); `refuse` is a miss no other bytes can complete, the entry itself or an importer that was already tried. The closure of every outcome imports only files of one coherent group: a live file with the live files it imports, or the proven file with the proven files it imports.
 * @param state the memory of this capture, changed on `restart`
 * @param provenHas whether the last proven snapshot holds bytes for a path
 * @see ./🧪️tests/🟦️.ts the vectors and the oracle */
export function tornMissV1(state:TornStateV1,miss:Readonly<{path:string;importer:string|null}>,provenHas:(path:string)=>boolean):"proven"|"restart"|"refuse"{
 const{path,importer}=miss;
 if(importer===null)return"refuse";
 if(!state.excluded.has(path)&&provenHas(path))return"proven";
 if(state.excluded.has(importer))return"refuse";
 state.cause.set(importer,path);
 if(!state.forced.has(importer)&&provenHas(importer))state.forced.add(importer);else state.excluded.add(importer);
 return"restart";
}
/** 🕳️ The holes of a finished state: one per held or removed importer, naming the exact path it needed. */
export const tornHolesV1=(state:TornStateV1):readonly TornHoleV1[]=>[...state.cause].sort(([left],[right])=>left<right?-1:left>right?1:0).map(([importer,path])=>Object.freeze({path,importer,reason:state.excluded.has(importer)?"importer-left-the-closure"as const:"importer-held-at-proven-bytes"as const}));
/** 🧪️ The pure model of a capture: walks the imports of `live` from `entry` (a path that is not in `live` is missing, a file in `forced` reads its proven imports) and applies {@link tornMissV1} until the closure is complete. Answers each reached path with the bytes group it was read from, or `undefined` when the miss is refused. */
export function tornWalkV1(entry:string,live:Readonly<Record<string,readonly string[]>>,proven:Readonly<Record<string,readonly string[]>>,rounds:number=contract.rounds):Readonly<{files:Readonly<Record<string,"live"|"proven">>;holes:readonly TornHoleV1[]}>|undefined{
 const state=tornStateV1();
 for(let round=0;round<rounds;round++){
  const files:Record<string,"live"|"proven">={},holes:TornHoleV1[]=[],stack:[string,string|null][]=[[entry,null]];let restart=false;
  while(stack.length&&!restart){
   const[path,importer]=stack.pop()!;if(path in files)continue;
   const present=path in live&&!state.excluded.has(path);
   if(!present){
    const decision=tornMissV1(state,{path,importer},target=>target in proven);
    if(decision==="refuse")return undefined;
    if(decision==="restart"){restart=true;break;}
    files[path]="proven";holes.push(Object.freeze({path,importer,reason:"proven-bytes-for-absent-file"as const}));
    for(const next of proven[path]!)stack.push([next,path]);
    continue;
   }
   const group=state.forced.has(path)?"proven":"live";files[path]=group;
   for(const next of(group==="proven"?proven[path]!:live[path]!))stack.push([next,path]);
  }
  if(!restart)return Object.freeze({files:Object.freeze(files),holes:Object.freeze([...holes,...tornHolesV1(state)])});
 }
 return undefined;
}
