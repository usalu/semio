import {createReadStream,existsSync,lstatSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {join} from "node:path";

const ROOT="/Users/ueli/Documents/semio",STORE="/Volumes/semio-store";
const M=join(ROOT,"🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree");
const OUT=join(ROOT,".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️05/GET-PROCEDURAL-3D-WORKING-END-TO-END/🗑️generated");
const LIST=process.env.LIST??`${process.env.HOME}/semio-g1-m02-setup/backup-unpublished-20261211/files-since-0300.txt`,TAG=process.env.TAG??"";
mkdirSync(OUT,{recursive:true});
const J=await import(join(M,"📒️journal/🟦️.ts"));
const BK=await import(join(M,"🔁️replica/📇️book/🟦️.ts"));
const ST=await import(join(M,"🔁️replica/💾️state/🟦️.ts"));
const MG=await import(join(M,"🔁️replica/🔀️merge/🟦️.ts"));
const guard=():void=>{const rss=process.memoryUsage().rss;if(rss>1.5e9){console.error("rss over 1.5GB, abort",rss);process.exit(3);}};

const variants=(p:string):string[]=>[...new Set([p,p.normalize("NFC"),p.normalize("NFD"),p.replaceAll("️",""),p.normalize("NFC").replaceAll("️","")])];
const listed=readFileSync(LIST,"utf8").split("\n").filter(line=>line!=="").map(line=>line.replace(/^\.\//,""));
const strip=(p:string)=>p.replaceAll("️","").normalize("NFC");
const wantedBy=new Map<string,string>();
const addWanted=(p:string)=>{for(const v of variants(p))wantedBy.set(v,p);};
for(const p of listed)addWanted(p);
const listedSet=new Set(listed);

const paths=BK.localPathsV1(ROOT);
const arrays=new Map<string,ArrayBufferView>(),rows=new Map<string,number>(),memo=new Map<string,Uint8Array>();
let pages:Buffer|undefined,pageUsed=0;
const pageBytes=1<<20;
const typed={u8:Uint8Array,u16:Uint16Array,u32:Uint32Array,i32:Int32Array,f64:Float64Array,text:Uint8Array} as const;
const header=await ST.readCheckpointV1(paths.checkpoint,(name:string,length:number)=>{
 if(name==="memo:cursors"||name==="memo:clock"){const bytes=new Uint8Array(length);memo.set(name.slice(5),bytes);return bytes;}
 const kind=(ST.checkpointPartsV1 as Record<string,keyof typeof typed>)[name];
 if(kind===undefined||name.startsWith("folds.")||name.startsWith("dirs.")||name.endsWith(".targets"))return undefined;
 const width=(ST.partWidthV1 as Record<string,number>)[kind]!;
 if(name==="book.pages"){pages=Buffer.allocUnsafe(Math.ceil(length/pageBytes)*pageBytes);pageUsed=length;return pages.subarray(0,length);}
 const stride=name.endsWith(".sha")?32:1,count=length/width/stride,capacity=count*stride+(name==="book.starts"?1:0),array=new typed[kind](capacity);
 arrays.set(name,array);rows.set(name,count);
 return new Uint8Array(array.buffer,0,length);
});
if(header===undefined)throw Error("no checkpoint");
const get=<T>(name:string):T=>arrays.get(name) as unknown as T;
const meta=get<Float64Array>("meta");
const list:Buffer[]=[];
if(pages!==undefined)for(let offset=0;offset<pages.length;offset+=pageBytes)list.push(pages.subarray(offset,offset+pageBytes));
const origins=Buffer.from(get<Uint8Array>("origins")).toString("utf8");
const book=new BK.ReplicaBookV1(),files=new BK.CompactTableV1(book,true),manifest=new BK.CompactTableV1(book,false);
book.adopt({starts:get("book.starts"),lengths:get("book.lengths"),hashes:get("book.hashes"),folded:get("book.folded"),pages:list,used:list.length===0?pageBytes:pageUsed-(list.length-1)*pageBytes},header.paths,origins===""?[]:origins.split("\n"));
files.adopt({flags:get("files.flags"),ms:get("files.ms"),counter:get("files.counter"),origin:get("files.origin"),bytes:get("files.bytes"),sha:get("files.sha"),mtime:get("files.mtime"),seen:get("files.seen")},get("fold"),meta[0]!);
const queueIds=new Set<number>(get<Int32Array>("queue.ids"));
const qcol={flags:get<Uint8Array>("queue.flags"),ms:get<Float64Array>("queue.ms"),counter:get<Uint32Array>("queue.counter"),origin:get<Uint16Array>("queue.origin"),bytes:get<Float64Array>("queue.bytes"),sha:get<Uint8Array>("queue.sha")};
manifest.reserve(files.flags.length);
manifest.adoptRows(get<Int32Array>("queue.ids"),qcol);
const found=await ST.readWalV1(paths.wal);
let walRecords=0,walApplied=false;
if(found!==undefined&&found.scan.verdict!=="corrupt"&&found.scan.generation===header.generation){
 walApplied=true;
 for(const payload of found.scan.payloads)for(const record of ST.decodeRecordsV1(payload)){
  walRecords++;
  if(record.kind==="memo"){if(record.value===null)memo.delete(record.name);else memo.set(record.name,record.value);continue;}
  if(record.kind==="files"){
   if(record.entry===null){const id=book.find(record.path);if(id!==undefined)files.clearId(id);}else files.write(book.intern(record.path),record.entry);
  }else{
   const id=book.intern(record.path);
   if(record.entry===null){queueIds.delete(id);}else{manifest.write(id,record.entry);queueIds.add(id);}
  }
 }
}
const cursors=JSON.parse(Buffer.from(memo.get("cursors")??Buffer.from("{}")).toString("utf8"));
guard();
console.error("state loaded",{generation:header.generation,paths:header.paths,files:meta[2],queue:queueIds.size,walRecords,walApplied,rss:process.memoryUsage().rss});

type Reg={hlc:string;sha:string;bytes:number;operation:string;mtimeMs:number}|undefined;
const register=new Map<string,Reg>(),queued=new Map<string,{hlc:string;operation:string;sha?:string;bytes?:number}|undefined>();
const findId=(p:string):number|undefined=>{for(const v of variants(p)){const id=book.find(v);if(id!==undefined)return id;}return undefined;};
const idOf=new Map<string,number|undefined>();
let liveCount=0;for(let id=0;id<files.flags.length;id++)if((files.flags[id]!&1)===1)liveCount++;
console.error("live files rows",liveCount,"cargo",findId("Cargo.lock"),findId("Cargo.lock")!==undefined&&files.live(findId("Cargo.lock")!));
for(const p of listed){
 const id=findId(p);idOf.set(p,id);
 if(id!==undefined&&files.live(id)){const e=files.entryAt(id) as any;register.set(p,{hlc:e.hlc,sha:e.sha256??"",bytes:e.bytes??0,operation:e.operation,mtimeMs:files.mtime[id]!});}
 else register.set(p,undefined);
 if(id!==undefined&&queueIds.has(id)&&manifest.live(id)){const e=manifest.entryAt(id) as any;queued.set(p,{hlc:e.hlc,operation:e.operation,sha:e.sha256,bytes:e.bytes});}
}

const walkDirty:string[]=[],walkMissing:string[]=[];
{
 const ids=[...files.ids()].filter(id=>files.operationAt(id)==="put");
 let walkStatErrors=0,hashed=0,racyHashed=0;
 const queue=ids.slice();
 const worker=async()=>{for(;;){const id=queue.pop();if(id===undefined)return;const name=book.name(id),abs=join(ROOT,name);
  let st;try{st=lstatSync(abs);}catch(e:any){if(e.code==="ENOENT"||e.code==="ENOTDIR")walkMissing.push(name);else walkStatErrors++;continue;}
  if(st.isFile()&&st.size===files.bytes[id]&&st.mtimeMs===files.mtime[id])continue;
  if(!st.isFile()){walkDirty.push(name);continue;}
  hashed++;const h=await hashFile(abs);if(h!==files.shaAt(id))walkDirty.push(name);else racyHashed++;}};
 const hashFile=(file:string):Promise<string>=>new Promise((resolve,reject)=>{const h=createHash("sha256");createReadStream(file).on("data",d=>h.update(d)).on("end",()=>resolve(h.digest("hex"))).on("error",reject);});
 await Promise.all(Array.from({length:24},worker));
 console.error("register walk",{registered:ids.length,hashed,sameContentNewStamp:racyHashed,dirty:walkDirty.length,missing:walkMissing.length,statErrors:walkStatErrors});
 for(const name of walkDirty)addWanted(name);
 for(const name of walkMissing)addWanted(name);
 for(const name of [...walkDirty,...walkMissing]){const id=book.find(name)!;register.set(name,{hlc:files.hlcAt(id),sha:files.shaAt(id),bytes:files.bytes[id]!,operation:files.operationAt(id)!,mtimeMs:files.mtime[id]!});const q=queueIds.has(id)&&manifest.live(id)?manifest.entryAt(id) as any:undefined;if(q)queued.set(name,{hlc:q.hlc,operation:q.operation,sha:q.sha256,bytes:q.bytes});}
}
const allRows=[...listed,...walkDirty,...walkMissing];
const queueTotal=queueIds.size;
const stateCursors=cursors.cursors??cursors;

type Entry={hlc:string;operation:"put"|"delete"|"link";sha256?:string;bytes?:number;executable?:boolean;target?:string};
const current=new Map<string,Entry>();
const target={get:(p:string)=>current.get(p),set:(p:string,e:Entry)=>{const w=wantedBy.get(p);if(w!==undefined)current.set(w,e);}};
let snapEntries=0;
const wantedKeys=new Set(wantedBy.keys());
const newPaths=listed.filter(p=>register.get(p)===undefined);const ourSet=new Set(newPaths),ourFold=new Map(newPaths.map(p=>[p.normalize("NFC").toLowerCase(),p])),ourAnc=new Set<string>();for(const p of newPaths){const parts=p.split("/");for(let i=1;i<parts.length;i++)ourAnc.add(parts.slice(0,i).join("/"));}
const clashes=new Map<string,{path:string;type:string;ours:string;entry:any}>();
const clashCheck=(p:string,e:any)=>{let hit:[string,string]|undefined;if(ourAnc.has(p))hit=["store-file-at-ancestor-of-ours",""];else{const parts=p.split("/");for(let i=1;i<parts.length;i++){const q=parts.slice(0,i).join("/");if(ourSet.has(q)){hit=["store-path-below-our-file",q];break;}}}if(hit===undefined){const o=ourFold.get(p.normalize("NFC").toLowerCase());if(o!==undefined&&o!==p)hit=["case-or-normalisation-alias",o];}if(hit===undefined)return;const old=clashes.get(p);if(old===undefined||e.hlc>old.entry.hlc)clashes.set(p,{path:p,type:hit[0],ours:hit[1],entry:e});};
const filtered={get:(p:string)=>wantedKeys.has(p)?current.get(wantedBy.get(p)!):undefined,set:(p:string,e:Entry)=>{snapEntries++;clashCheck(p,e);if(snapEntries%200000===0)guard();if(wantedKeys.has(p))current.set(wantedBy.get(p)!,e);}};
const snapshot=await J.readNewestSnapshotV1(STORE,undefined,()=>filtered as any);
if(snapshot===undefined)throw Error("no snapshot");
console.error("snapshot",snapshot.hlc,"entries",snapEntries,"matched",current.size,"rss",process.memoryUsage().rss);
const snapEntry=new Map(current);
const heads=await J.readFlatHeadsV1(STORE);
const headsAt=Date.now();
type Ev={origin:string;hlc:string;operation:string;sha256?:string;bytes?:number;base:string|null};
const history=new Map<string,Ev[]>();
let scanned=0,matched=0;
const errors:string[]=[];
for(const origin of await J.listOriginsV1(STORE)){
 const head=heads.get(origin);
 if(head===undefined)continue;
 let cursor=snapshot.cursors[origin]??{segment:0,bytes:0};
 for(;;){
  if(cursor.segment>head.segment||(cursor.segment===head.segment&&cursor.bytes>=head.bytes))break;
  let read;
  try{read=await J.readEventSpansV1(STORE,origin,cursor,1,head);}catch(error){
   errors.push(`${origin} ${cursor.segment}:${cursor.bytes} ${(error as Error).message}`);
   const name=String(cursor.segment).padStart(12,"0")+".jsonl",data=readFileSync(join(STORE,"v1","origins",origin,"segments",name));
   const limit=cursor.segment===head.segment?head.bytes:data.length,events=[];let pos=cursor.segment===head.segment||true?cursor.bytes:0,skipped=0;
   while(pos<limit){const nl=data.indexOf(10,pos);if(nl<0||nl>=limit)break;const line=data.toString("utf8",pos,nl);pos=nl+1;if(line==="")continue;try{events.push(J.requireEventV1(JSON.parse(line)));}catch{skipped++;}}
   errors.push(`${origin} ${cursor.segment}: tolerant read ${events.length} events, skipped ${skipped} corrupt lines`);
   read={events,ends:[],cursor:cursor.segment>=head.segment?{segment:head.segment,bytes:limit}:{segment:cursor.segment+1,bytes:0}};
  }
  scanned+=read.events.length;
  const mine=[];
  for(const ev of read.events){clashCheck(ev.path,{hlc:ev.hlc,operation:ev.operation,sha256:ev.sha256});const w=wantedBy.get(ev.path);if(w===undefined)continue;matched++;(history.get(w)??history.set(w,[]).get(w)!).push({origin,hlc:ev.hlc,operation:ev.operation,sha256:ev.sha256,bytes:ev.bytes,base:ev.base});mine.push({...ev,path:w});}
  J.foldEventsV1({get:(p:string)=>current.get(p),set:(p:string,e:Entry)=>{current.set(p,e);}},mine);
  if(read.cursor.segment===cursor.segment&&read.cursor.bytes===cursor.bytes)break;
  cursor=read.cursor;guard();
 }
}
console.error("events scanned",scanned,"matched",matched,"errors",errors.length,"rss",process.memoryUsage().rss);

const hashFile=(file:string):Promise<string>=>new Promise((resolve,reject)=>{const h=createHash("sha256");createReadStream(file).on("data",d=>h.update(d)).on("end",()=>resolve(h.digest("hex"))).on("error",reject);});
const readBlob=(sha:string):Buffer|undefined=>{try{return readFileSync(J.blobPathV1(STORE,sha));}catch{return undefined;}};
const tarTime=lstatSync(`${process.env.HOME}/semio-g1-m02-setup/backup-unpublished-20261211/files-since-0300.tar`).mtimeMs;
const originOf=(hlc:string)=>hlc.split("-").slice(2).join("-");
const rowsOut:any[]=[];
for(const p of allRows){
 const abs=join(ROOT,p);
 let local:any={exists:false};const group=listedSet.has(p)?"list":"walk";
 try{const st=lstatSync(abs);local={exists:true,isFile:st.isFile(),bytes:st.size,mtimeMs:st.mtimeMs,sha:st.isFile()?await hashFile(abs):undefined,afterBackup:st.mtimeMs>tarTime};}catch{}
 const base=register.get(p),store=current.get(p),snap=snapEntry.get(p),q=queued.get(p);
 const hist=(history.get(p)??[]).sort((a,b)=>a.hlc<b.hlc?-1:1);
 let cls:string,sub="";
 const L=local.sha;
 if(!local.exists)cls="local-missing";
 else if(store===undefined){cls=base?.operation==="put"?"d":"a";sub=base?.operation==="put"?"store-has-no-entry-but-base-exists":"new-local-only";}
 else if(store.operation==="delete"){cls="d";sub=base?.operation==="put"?"base-existed":"never-had-base";}
 else if(store.operation==="link"){cls="b";sub="store-is-link";}
 else if(base?.operation!=="put"){cls="c";sub=store.sha256===L?"identical":"differs";}
 else if(store.sha256===base.sha){cls="a";sub=store.hlc===base.hlc?"same-hlc":"same-sha-newer-hlc";}
 else if(store.sha256===L){cls="a";sub="store-already-equals-local";}
 else{cls="b";sub=L===base.sha?"no-local-change":"edited";}
 let merge:any=undefined;
 if(cls==="b"&&sub==="edited"&&store?.operation==="put"&&local.bytes<8<<20){
  const bb=readBlob(base!.sha),tb=readBlob(store.sha256!);
  if(bb&&tb){const out=MG.mergeTextV1(new Uint8Array(bb),new Uint8Array(readFileSync(abs)),new Uint8Array(tb));merge=out.clean?{clean:true}:{clean:false,reason:out.reason};}
  else merge={clean:false,reason:"blob-missing",baseBlob:!!bb,storeBlob:!!tb};
 }
 rowsOut.push({path:p,group,cls,sub,id:idOf.get(p),flag:idOf.get(p)===undefined?undefined:files.flags[idOf.get(p)!],local:{...local},base,store:store&&{hlc:store.hlc,origin:originOf(store.hlc),op:store.operation,sha:store.sha256,bytes:store.bytes},snapshotEntry:snap&&{hlc:snap.hlc,sha:snap.sha256},queued:q,intervening:hist.filter(e=>!base||e.hlc>base.hlc).map(e=>({origin:e.origin,hlc:e.hlc,op:e.operation,sha:e.sha256?.slice(0,12),bytes:e.bytes})),merge});
 guard();
}
const counts:Record<string,number>={};
for(const r of rowsOut){if(r.cls==="c"&&r.sub==="differs"&&r.store?.sha){const blob=J.blobPathV1(STORE,r.store.sha);const out=Bun.spawnSync(["git","diff","--no-index","--numstat","--",blob,join(ROOT,r.path)]);r.diffstat=out.stdout.toString().split("\t").slice(0,2).join("/");}}
for(const r of rowsOut){const k=`${r.group}:${r.cls}:${r.sub}`;counts[k]=(counts[k]??0)+1;counts[r.cls]=(counts[r.cls]??0)+1;}
writeFileSync(join(OUT,`fleet-convergence-classify${TAG}.json`),JSON.stringify({walk:{dirty:walkDirty.length,missing:walkMissing.length},clashes:[...clashes.values()].filter(c=>c.entry.operation!=="delete"),generatedMs:Date.now(),headsAt,snapshotHlc:snapshot.hlc,snapEntries,scanned,matched,errors,queueTotal,stateCursors,heads:Object.fromEntries([...heads].map(([k,v])=>[k,v])),counts,rows:rowsOut},null,1));
console.error("counts",counts,"rss",process.memoryUsage().rss);
