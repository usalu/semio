import {createHash} from "node:crypto";
import {createReadStream} from "node:fs";
import {lstat,stat,writeFile} from "node:fs/promises";
import {join} from "node:path";
import {load,STORE,type Ev} from "./wipe-recovery-load.ts";
import {blobPathV1,winsV1,type FleetManifestEntryV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/📒️journal/🟦️.ts";
const ROOT="/Users/ueli/Documents/semio",LANE="/Users/ueli/.lv/o/3f08/s/repo-2",OUT=`${ROOT}/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/🗑️generated/recovery`;
if(!OUT.includes("generated/recovery"))throw Error("out");
const ms=(h:string)=>Number(h.split("-")[0]);
const {snap,events}=await load();
const m06=events.filter(e=>e.o==="g1-m06");
const dels=m06.filter(e=>e.operation==="delete");
const clusters:Ev[][]=[];for(const e of dels){const c=clusters.at(-1);if(c&&ms(e.hlc)-ms(c.at(-1)!.hlc)<=60000)c.push(e);else clusters.push([e]);}
const wipe=clusters.reduce((a,b)=>b.length>a.length?b:a);
const dStart=wipe[0].hlc,dEnd=wipe.at(-1)!.hlc;
const wipeSet=new Set(wipe.map(e=>e.hlc));
console.log("wipe cluster",wipe.length,dStart,dEnd,new Date(ms(dStart)).toISOString(),new Date(ms(dEnd)).toISOString(),"clusters",clusters.map(c=>c.length));
const byPath=new Map<string,Ev[]>();for(const e of events){let l=byPath.get(e.path);if(!l)byPath.set(e.path,l=[]);l.push(e);}
const sha=(f:string)=>new Promise<string>((res,rej)=>{const h=createHash("sha256");createReadStream(f).on("data",c=>h.update(c)).on("end",()=>res(h.digest("hex"))).on("error",rej);});
const disk=async(f:string)=>{try{const s=await lstat(f);if(s.isSymbolicLink())return {kind:"link" as const};if(!s.isFile())return {kind:"other" as const};return {kind:"file" as const,sha:await sha(f),exec:(s.mode&0o111)!==0,mtime:s.mtimeMs};}catch{return {kind:"absent" as const};}};
const laneSha=async(p:string)=>{const d=await disk(join(LANE,p));return d.kind==="file"?d.sha:undefined;};
async function pool<T,R>(items:T[],n:number,f:(t:T)=>Promise<R>):Promise<R[]>{const out=new Array<R>(items.length);let i=0;await Promise.all(Array.from({length:n},async()=>{while(i<items.length){const k=i++;out[k]=await f(items[k]);}}));return out;}
const isUnder=(p:string,d:string)=>p===d||p.startsWith(d+"/");
const skipRoot=(p:string)=>isUnder(p,".git")||isUnder(p,".cache");
const P=new Set<string>(wipe.map(e=>e.path));
for(const e of m06)if(e.operation==="put"&&e.hlc>dEnd)P.add(e.path);
const preOf=(p:string):FleetManifestEntryV1|undefined=>{let best=snap.manifest.get(p);for(const e of byPath.get(p)??[]){if(e.hlc>=dStart)break;const ent:FleetManifestEntryV1={hlc:e.hlc,operation:e.operation,sha256:e.sha256,bytes:e.bytes,executable:e.executable,target:e.target};if(!best||winsV1(ent.hlc,best.hlc))best=ent;}return best;};
type Row={path:string;cls:string;pre?:FleetManifestEntryV1;cur?:string;curExec?:boolean;note?:string};
const rows:Row[]=[];
const blobOk=async(e:FleetManifestEntryV1)=>{try{const s=await stat(blobPathV1(STORE,e.sha256!));return s.size===e.bytes;}catch{return false;}};
const restoreStart=m06.find(e=>e.operation==="put"&&e.hlc>dEnd)!.hlc;
const entryOfEvent=(e:Ev):FleetManifestEntryV1=>({hlc:e.hlc,operation:e.operation,sha256:e.sha256,bytes:e.bytes,executable:e.executable,target:e.target});
async function classify(p:string,inBurst:boolean):Promise<Row>{
 const pre=preOf(p);
 if(!pre)return {path:p,cls:"skip-no-pre-wipe-event"};
 if(pre.operation==="delete")return {path:p,cls:"skip-deleted-before-wipe",pre};
 if(pre.operation==="link")return {path:p,cls:"skip-link",pre};
 const cur=await disk(join(ROOT,p));
 const ls=await laneSha(p);
 const legit=(byPath.get(p)??[]).filter(e=>e.hlc>dStart&&!wipeSet.has(e.hlc)&&!(e.o==="g1-m06"&&e.operation==="put"&&e.hlc>dEnd&&e.sha256===ls));
 let target:FleetManifestEntryV1=pre;for(const e of legit){const t=entryOfEvent(e);if(winsV1(t.hlc,target.hlc))target=t;}
 const curSha=cur.kind==="file"?cur.sha:undefined;
 if(legit.some(e=>e.hlc>restoreStart&&e.operation!=="put"||e.hlc>restoreStart&&e.sha256!==pre.sha256||e.hlc>restoreStart&&target!==pre))return {path:p,cls:"skip-later-legitimate-edit",pre,cur:curSha,note:`target ${target.operation} ${target.sha256?.slice(0,10)} ${target.hlc}; disk ${cur.kind} ${curSha?.slice(0,10)}`};
 if(target.operation==="delete")return {path:p,cls:cur.kind==="absent"?"skip-legit-delete-in-window":"skip-legit-delete-but-present",pre,cur:curSha,note:target.hlc};
 if(target.operation==="link")return {path:p,cls:"skip-link",pre};
 if(cur.kind==="link"||cur.kind==="other")return {path:p,cls:"unsure-disk-not-a-file",pre};
 if(cur.kind==="file"&&cur.sha===target.sha256&&cur.exec===!!target.executable)return {path:p,cls:"intact",pre:target};
 if(!await blobOk(target))return {path:p,cls:"unsure-blob-missing",pre:target,cur:curSha};
 if(cur.kind==="absent")return {path:p,cls:inBurst?"restore-absent":"restore-absent-outside-burst",pre:target};
 const known=new Set<string>([...(byPath.get(p)??[]).map(e=>e.sha256!).filter(Boolean)]);if(ls)known.add(ls);
 const snapEntry=snap.manifest.get(p);if(snapEntry?.sha256)known.add(snapEntry.sha256);
 if(cur.sha===target.sha256)return {path:p,cls:"restore-mode-only",pre:target,cur:cur.sha,curExec:cur.exec};
 if(!known.has(cur.sha!))return {path:p,cls:"unsure-disk-has-unknown-newer-content",pre:target,cur:cur.sha,curExec:cur.exec};
 return {path:p,cls:target===pre?"restore-edited":"restore-edited-newer-window-edit",pre:target,cur:cur.sha,curExec:cur.exec};
}
const list=[...P];
rows.push(...await pool(list,32,p=>classify(p,true)));
let outside=0,universe=0;const outRows:string[]=[];
for(const [p,ent] of snap.manifest as Map<string,FleetManifestEntryV1>){}
const cand:string[]=[];
const seen=new Set<string>();
const consider=(p:string)=>{if(seen.has(p)||P.has(p)||skipRoot(p))return;seen.add(p);const pre=preOf(p);if(pre&&pre.operation==="put")cand.push(p);};
for(const p of snap.manifest.keys())consider(p);for(const p of byPath.keys())consider(p);
universe=cand.length;
const absent=(await pool(cand,64,async p=>(await disk(join(ROOT,p))).kind==="absent"?p:undefined)).filter((x):x is string=>!!x);
const inLane=(await pool(absent,32,async p=>(await laneSha(p))!==undefined?p:undefined)).filter((x):x is string=>!!x);
for(const p of absent)if(!inLane.includes(p))rows.push({path:p,cls:"left-out-absent-before-wipe-not-in-lane"});
rows.push(...await pool(inLane,32,p=>classify(p,false)));
const counts:Record<string,number>={};for(const r of rows)counts[r.cls]=(counts[r.cls]??0)+1;
console.log({P:P.size,universeOutsideBurst:universe,absentOutside:absent.length,counts});
await writeFile(`${OUT}/plan.json`,JSON.stringify({generatedAt:new Date().toISOString(),dStart,dEnd,wipeDeletes:wipe.length,snapshot:snap.hlc,counts,rows},null,0));
