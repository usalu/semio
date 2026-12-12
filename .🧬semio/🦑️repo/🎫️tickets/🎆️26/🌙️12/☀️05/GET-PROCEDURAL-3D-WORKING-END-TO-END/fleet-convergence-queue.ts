import {createReadStream,existsSync,lstatSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {join} from "node:path";

const ROOT="/Users/ueli/Documents/semio",STORE="/Volumes/semio-store";
const M=join(ROOT,"🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree");
const OUT=join(ROOT,".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️05/GET-PROCEDURAL-3D-WORKING-END-TO-END/🗑️generated");
const LIST=`${process.env.HOME}/semio-g1-m02-setup/backup-unpublished-20261211/files-since-0300.txt`;
mkdirSync(OUT,{recursive:true});
const J=await import(join(M,"📒️journal/🟦️.ts"));
const BK=await import(join(M,"🔁️replica/📇️book/🟦️.ts"));
const ST=await import(join(M,"🔁️replica/💾️state/🟦️.ts"));
const MG=await import(join(M,"🔁️replica/🔀️merge/🟦️.ts"));
const guard=():void=>{const rss=process.memoryUsage().rss;if(rss>1.5e9){console.error("rss over 1.5GB, abort",rss);process.exit(3);}};

const variants=(p:string):string[]=>[...new Set([p,p.normalize("NFC"),p.normalize("NFD"),p.replaceAll("️",""),p.normalize("NFC").replaceAll("️","")])];
const listed=readFileSync(LIST,"utf8").split("\n").filter(line=>line!=="").map(line=>line.replace(/^\.\//,""));
const strip=(p:string)=>p.replaceAll("️","").normalize("NFC");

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


const stateCursorsRaw=cursors.cursors??cursors;
const t0=Date.now();
type E={hlc:string;operation:string;sha256?:string;bytes?:number};
const winner=new Map<string,E>();
for(const id of queueIds){const e=manifest.entryAt(id) as any;winner.set(book.name(id),{hlc:e.hlc,operation:e.operation,sha256:e.sha256,bytes:e.bytes});}
const queuedCount=winner.size;
const heads=await J.readFlatHeadsV1(STORE);
let tailEvents=0;const errors:string[]=[];
for(const origin of await J.listOriginsV1(STORE)){
 const head=heads.get(origin);if(head===undefined)continue;
 let cursor=stateCursorsRaw[origin]??{segment:0,bytes:0};
 for(;;){
  if(cursor.segment>head.segment||(cursor.segment===head.segment&&cursor.bytes>=head.bytes))break;
  let read;
  try{read=await J.readEventSpansV1(STORE,origin,cursor,1,head);}catch(error){
   errors.push(`${origin} ${cursor.segment}:${cursor.bytes} ${(error as Error).message}`);
   const name=String(cursor.segment).padStart(12,"0")+".jsonl",data=readFileSync(join(STORE,"v1","origins",origin,"segments",name));
   const limit=cursor.segment===head.segment?head.bytes:data.length,events:any[]=[];let pos=cursor.bytes,skipped=0;
   while(pos<limit){const nl=data.indexOf(10,pos);if(nl<0||nl>=limit)break;const line=data.toString("utf8",pos,nl);pos=nl+1;if(line==="")continue;try{events.push(J.requireEventV1(JSON.parse(line)));}catch{skipped++;}}
   read={events,ends:[],cursor:cursor.segment>=head.segment?{segment:head.segment,bytes:limit}:{segment:cursor.segment+1,bytes:0}};
  }
  tailEvents+=read.events.length;
  J.foldEventsV1({get:(p:string)=>winner.get(p) as any,set:(p:string,e:any)=>{winner.set(p,e);}},read.events);
  if(read.cursor.segment===cursor.segment&&read.cursor.bytes===cursor.bytes)break;
  cursor=read.cursor;guard();
 }
}
console.error("tail events",tailEvents,"winners",winner.size,"queued",queuedCount,"errors",errors.length,"ms",Date.now()-t0,"rss",process.memoryUsage().rss);
const regOf=(p:string)=>{const id=book.find(p);return id!==undefined&&files.live(id)?{op:files.operationAt(id),sha:files.shaAt(id),hlc:files.hlcAt(id)}:undefined;};
const tally:Record<string,number>={};const bump=(k:string)=>{tally[k]=(tally[k]??0)+1;};
const conflicts:any[]=[],overwrites:any[]=[];
const hashFile=(file:string):Promise<string>=>new Promise((resolve,reject)=>{const h=createHash("sha256");createReadStream(file).on("data",d=>h.update(d)).on("end",()=>resolve(h.digest("hex"))).on("error",reject);});
const todo=[...winner.entries()].filter(([p,e])=>e.operation==="put");
bump("winners:put:"+todo.length);
for(const [,e] of winner)if(e.operation!=="put")bump("winners:"+e.operation);
let index=0;
const worker=async()=>{for(;;){const i=index++;if(i>=todo.length)return;const [p,e]=todo[i]!;
 const abs=join(ROOT,p);let st;try{st=lstatSync(abs);}catch{bump("local-missing(materialise)");continue;}
 if(!st.isFile()){bump("local-not-file");continue;}
 const hlcMs=Number(e.hlc.split("-")[0]),newer=st.mtimeMs>=hlcMs-120000;
 if(st.size===e.bytes&&!newer){bump("same-size-older-mtime(assumed-same-or-store-wins)");continue;}
 if(st.size!==e.bytes&&!newer){bump("size-differs-older-mtime(store-overwrites-local)");if(overwrites.length<100000)overwrites.push({p,hlc:e.hlc,local:st.size,store:e.bytes,mtime:st.mtimeMs});continue;}
 const sha=await hashFile(abs);
 if(sha===e.sha256){bump("local-newer-but-identical");continue;}
 const r=regOf(p);bump("LOCAL-NEWER-AND-DIFFERS(held-back-and-published-on-top)");conflicts.push({p,hlc:e.hlc,origin:e.hlc.split("-").slice(2).join("-"),store:e.bytes,local:st.size,mtime:st.mtimeMs,reg:r});
 guard();}};
await Promise.all(Array.from({length:24},worker));
console.error("tally",tally,"ms",Date.now()-t0,"rss",process.memoryUsage().rss);
// m02 storm winners
const mine=new Map<string,E>();
const snap=await J.readNewestSnapshotV1(STORE,undefined,()=>({get:(p:string)=>mine.get(p),set:(p:string,e:any)=>{if(e.hlc.endsWith("-g1-m02")&&e.hlc>="1796000000000")mine.set(p,e);}}) as any);
const snapMine=mine.size;
for(const [p,e] of mine){}
const finalMine:any[]=[];
for(const origin of await J.listOriginsV1(STORE)){
 const head=heads.get(origin);if(!head)continue;
 let cursor=snap!.cursors[origin]??{segment:0,bytes:0};
 for(;;){
  if(cursor.segment>head.segment||(cursor.segment===head.segment&&cursor.bytes>=head.bytes))break;
  let read;try{read=await J.readEventSpansV1(STORE,origin,cursor,1,head);}catch{break;}
  for(const ev of read.events){const cur=mine.get(ev.path);if(cur!==undefined||origin==="g1-m02"){if(J.winsV1(ev.hlc,cur?.hlc))mine.set(ev.path,{hlc:ev.hlc,operation:ev.operation,sha256:ev.sha256,bytes:ev.bytes});}}
  if(read.cursor.segment===cursor.segment&&read.cursor.bytes===cursor.bytes)break;cursor=read.cursor;guard();
 }
}
const day=(h:string)=>new Date(Number(h.split("-")[0])).toISOString().slice(0,13);
const byHour:Record<string,number>={};for(const [,e] of mine)if(e.hlc.endsWith("-g1-m02"))byHour[day(e.hlc)]=(byHour[day(e.hlc)]??0)+1;
const m02Winners=[...mine.entries()].filter(([,e])=>e.hlc.endsWith("-g1-m02"));
writeFileSync(join(OUT,"fleet-convergence-queue.json"),JSON.stringify({generatedMs:Date.now(),queuedCount,winners:winner.size,tailEvents,errors,tally,conflicts,overwritesSample:overwrites.slice(0,300),overwritesCount:overwrites.length,m02:{snapshotMine:snapMine,finalWinnersFromM02:m02Winners.length,byHour,sample:m02Winners.slice(0,50).map(([p,e])=>({p,hlc:e.hlc,op:e.operation}))}},null,1));
console.error("m02 winners",{snapMine,final:m02Winners.length,byHour},"rss",process.memoryUsage().rss);
