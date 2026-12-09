import {processPidExistsV1} from "../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟨️.mjs"
import { refuseBuildV1 } from "../../../📖️texts/🟦️.ts";
import{closeSync,existsSync,mkdirSync,openSync,readSync,readdirSync,rmSync,statSync,writeSync}from"node:fs";
import{dirname,join}from"node:path";
import{rowKeyV1}from"../🧮️fact-rows/🟨️.mjs";
import{createKeyTableV1}from"../🔑️key-table/🟨️.mjs";

/** 📏️ The declared limits of the row log: the bytes buffered before a write, the rows of one batch, the gap and the length of one coalesced read. */
export const ROW_LOG_POLICY_V1=Object.freeze({flushBytes:4194304,batchRows:2048,gapBytes:65536,spanBytes:4194304,staleSeconds:3600});
const P=ROW_LOG_POLICY_V1,EXTENSION=".rows",NEWLINE="\n",liveLogsV1=new Set();

/** 🌱️ A typed array grown to hold `length` entries (doubling, never shrinking). */
const grown=(array,length)=>{if(array.length>=length)return array;const next=new array.constructor(Math.max(length,array.length*2,1024));next.set(array);return next;};

/** 🏷️ The file name of the row log one process opens: `rl-<pid>-<time in base 36>-<serial>.rows`, the shape the closure proof of the graph store knows as a private spill. */
export const rowLogFileNameV1=(pid,time,serial)=>"rl-"+pid+"-"+time.toString(36)+"-"+serial+EXTENSION;
const alive=pid=>processPidExistsV1(pid);
/** 🧹️ Removes the logs of dead or long-gone processes next to `directory`, so a killed build leaves nothing behind for long. */
function sweepStaleLogsV1(directory){
 let names;try{names=readdirSync(directory);}catch{return;}
 const now=Date.now();
 for(const name of names){
  if(!name.endsWith(EXTENSION))continue;
  const path=join(directory,name);
  try{const owner=/^rl-([0-9]+)-/u.exec(name);if(now-statSync(path).mtimeMs>P.staleSeconds*1000||owner&&Number(owner[1])!==process.pid&&!alive(Number(owner[1])))rmSync(path,{force:true});}catch{}
 }
}

/**
 * 🗃️ An append-only log of observation rows on disk: every distinct row (by `rowKeyV1`) is written once as one JSON line when it is first observed, an owner keeps only the ids of its rows (4 bytes each) and its rows are read back in batches where they are consumed, so no list of rows ever exists in memory together. Rows are read after a JSON round trip, which is what every persisted record of the graph already is.
 * @see ../🌊️stream-patch/🟨️.mjs the consumer that reads the lists in batches
 */
export function createRowLogV1({path,policy=P}){
 mkdirSync(dirname(path),{recursive:true});sweepStaleLogsV1(dirname(path));
const descriptor=openSync(path,"w+"),exit=()=>{try{rmSync(path,{force:true});}catch{}};let table=createKeyTableV1(),ref;
 let api,count=0,scratch=Buffer.allocUnsafe(0),offsets=new Float64Array(1024),lengths=new Uint32Array(1024),pending=[],pendingBytes=0,written=0,size=0,closed=false,reads=0,readBytes=0;
 process.once("exit",exit);
 const flush=()=>{
  if(!pending.length)return;
  const buffer=Buffer.from(pending.join(""),"utf8");let at=0;
  while(at<buffer.length)at+=writeSync(descriptor,buffer,at,buffer.length-at,written+at);
  written+=buffer.length;pending=[];pendingBytes=0;
 };
 const require=()=>{if(closed)throw refuseBuildV1("invalid","graph.open-row-log-required");};
 const intern=row=>{
  if(table===undefined)throw refuseBuildV1("invalid","graph.writable-row-log-required-the-log-is");
  const key=rowKeyV1(row),next=count,id=table.intern(key,next);
  if(id!==next)return id;
  count++;
  const line=JSON.stringify(row)+NEWLINE,bytes=Buffer.byteLength(line);
  offsets=grown(offsets,id+1);lengths=grown(lengths,id+1);offsets[id]=size;lengths[id]=bytes;size+=bytes;
  pending.push(line);pendingBytes+=bytes;if(pendingBytes>=policy.flushBytes)flush();
  return id;
 };
 const readBatch=(ids,from,to)=>{
  flush();
  const count=to-from,order=Array.from({length:count},(_unused,at)=>from+at).sort((a,b)=>offsets[ids[a]]-offsets[ids[b]]),rows=new Array(count);
  let at=0;
  while(at<count){
   const first=ids[order[at]],start=offsets[first];let end=start+lengths[first],last=at;
   while(last+1<count){const next=ids[order[last+1]],gap=offsets[next]-end;if(gap>policy.gapBytes||offsets[next]+lengths[next]-start>policy.spanBytes)break;end=Math.max(end,offsets[next]+lengths[next]);last++;}
   if(scratch.length<end-start)scratch=Buffer.allocUnsafe(Math.max(end-start,policy.spanBytes));const buffer=scratch.subarray(0,end-start);let got=0;
   while(got<buffer.length){const read=readSync(descriptor,buffer,got,buffer.length-got,start+got);if(read<=0)throw refuseBuildV1("invalid","graph.complete-row-log-read-required");got+=read;}
   reads++;readBytes+=buffer.length;
   for(let item=at;item<=last;item++){const id=ids[order[item]],begin=offsets[id]-start;rows[order[item]-from]=JSON.parse(buffer.toString("utf8",begin,begin+lengths[id]));}
   at=last+1;
  }
  return rows;
 };
 const list=(ids,tails)=>{
  const length=ids.length+tails.reduce((sum,tail)=>sum+tail.length,0);
  const self={
   length,ids,tails,get log(){return api;},
   keys:function*(){for(const row of self.rows())yield rowKeyV1(row);},
   paths:function*(){for(const row of self.rows())yield row.path;},
   rows:function*(){for(const batch of self.batchesSync())yield*batch;},
   batchesSync:function*(){require();for(let at=0;at<ids.length;at+=policy.batchRows)yield readBatch(ids,at,Math.min(ids.length,at+policy.batchRows));for(const tail of tails)yield tail;},
   async*batches(){for(const batch of self.batchesSync()){yield batch;await new Promise(resolve=>setImmediate(resolve));}},
   concat(...more){return list(ids,[...tails,...more.filter(rows=>rows.length>0)]);},
   [Symbol.iterator](){return self.rows();},
  };
  return Object.freeze(self);
 };
 api=Object.freeze({
  path,
  /** 📖️ The rows of the given log ids, in the order of the ids, read in coalesced spans; ids are the numbers the lists of this log hold (`ids`), so a consumer can learn the row of a number once and never read it again. */
  read(ids){require();return readBatch(ids,0,ids.length);},
  /** 🔢️ The log id of one row (the row is written when the log lacks it): what a caller that learns the rows of a stored layer by its own ids asks once per distinct row. */
  id(row){require();return intern(row);},
  /** 🧊️ Settles the log between waves: writes the buffered lines and trims the offset and length arrays to the rows held, so a log that only waits for its owners' ids to be read at the seal keeps no slack and no unwritten text. */
  settle(){require();flush();if(offsets.length>count){offsets=offsets.slice(0,count);lengths=lengths.slice(0,count);}scratch=Buffer.allocUnsafe(0);},
  /** 🔒️ Ends the writes of the log once its part is shaped: the key table (20 bytes for each slot of an open addressed table at half load, 40 to 80 bytes for each distinct row) that only deduplicates rows while they arrive is dropped, and the lists keep reading their rows by id; a later `id`, `append` or `add` of a row is refused. A read of many waves that keeps every wave's log until the seal therefore holds only the offsets, the lengths and the ids of a finished wave. */
  seal(){require();api.settle();if(table!==undefined){table.clear();table=undefined;}},
  /** 🔢️ How many distinct rows the log holds, the size of the number space of its lists. */
  size:()=>count,
  /** 🧾️ Appends rows (written once per distinct row) and answers the list of them; further rows join the list of the same owner through `concat`. */
  append(rows){require();const ids=[];const seen=new Set();for(const row of rows){const id=intern(row);if(!seen.has(id)){seen.add(id);ids.push(id);}}return list(Uint32Array.from(ids),[]);},
  /** 🧱️ Opens a builder that keeps one owner's ids as they arrive, in batches, without a set of the rows. */
  builder(){
   require();let ids=new Uint32Array(1024),count=0,marks=new Uint8Array(Math.max(1,Math.ceil(count/8)));
   const mark=id=>{const byte=id>>>3;if(byte>=marks.length)marks=grown(marks,byte+1);const bit=1<<(id&7);if(marks[byte]&bit)return false;marks[byte]|=bit;return true;};
   return Object.freeze({
    add(rows){for(const row of rows){const id=intern(row);if(mark(id)){ids=grown(ids,count+1);ids[count++]=id;}}},
    addList(other){if(other.ids===undefined)throw refuseBuildV1("invalid","graph.row-log-list-required");for(const id of other.ids)if(mark(id)){ids=grown(ids,count+1);ids[count++]=id;}},
    addIds(list){for(const id of list)if(mark(id)){ids=grown(ids,count+1);ids[count++]=id;}},
    exclude(other){if(other.ids===undefined)throw refuseBuildV1("invalid","graph.row-log-list-required");for(const id of other.ids)mark(id);},
    finish(){const out=ids.slice(0,count);ids=new Uint32Array(0);marks=new Uint8Array(0);return list(out,[]);},
   });
  },
  list:ids=>list(Uint32Array.from(ids),[]),
  empty:list(new Uint32Array(0),[]),
  stats:()=>({rows:count,bytes:size,reads,readBytes,pendingBytes,tableBytes:table===undefined?0:table.bytes(),indexBytes:offsets.byteLength+lengths.byteLength,sealed:table===undefined}),
  close(){if(closed)return;closed=true;process.removeListener("exit",exit);liveLogsV1.delete(ref);try{closeSync(descriptor);}catch{}if(existsSync(path))rmSync(path,{force:true});table?.clear();table=undefined;count=0;},
 });
 ref=new WeakRef(api);liveLogsV1.add(ref);
 return api;
}

/**
 * 🧵️ The lists of the owners of one log whose rows arrive in several batches (the lines of a journal, read back one rows file after the other): `add` writes the rows of a batch into the log and keeps only their ids, `lists` answers one deduplicated list per owner in the order of its first batch. What a reader holds of an owner is 4 bytes per row however many batches it came in, while `list.concat` keeps the rows of every later batch as objects (a resumed whole-graph journal of 1,319 rows files held 38 million strings that way and grew to 21 GB).
 * @see ../🔖️journal/🟨️.mjs the resume that reads a journal back
 */
export function createOwnerListsV1(log){
 const parts=new Map();
 return Object.freeze({
  add(name,rows){let known=parts.get(name);if(known===undefined)parts.set(name,known=[]);known.push(log.append(rows).ids);},
  lists(){
   const out=new Map(),marks=new Uint8Array((log.size()>>>3)+1);
   for(const[name,chunks]of parts){
    if(chunks.length===1){out.set(name,log.list(chunks[0]));continue;}
    const ids=[];
    for(const chunk of chunks)for(const id of chunk){const byte=id>>>3,bit=1<<(id&7);if(marks[byte]&bit)continue;marks[byte]|=bit;ids.push(id);}
    for(const id of ids)marks[id>>>3]=0;
    out.set(name,log.list(ids));
   }
   parts.clear();return out;
  },
 });
}

/** 🧮️ The row logs this process holds open, for the report of retained memory: the key tables of the logs not sealed yet and the offsets, lengths and unwritten text of all of them, with the distinct rows they name. */
export function rowLogCollectionsV1(){
 let logs=0,sealed=0,rows=0,tableBytes=0,indexBytes=0;
 for(const held of liveLogsV1){const log=held.deref();if(log===undefined){liveLogsV1.delete(held);continue;}const stats=log.stats();logs++;if(stats.sealed)sealed++;rows+=stats.rows;tableBytes+=stats.tableBytes;indexBytes+=stats.indexBytes+stats.pendingBytes;}
 return[{name:"graph:rowLogs.keyTables ("+(logs-sealed)+" open of "+logs+")",entries:rows,bytes:tableBytes},{name:"graph:rowLogs.offsets ("+logs+" logs, "+sealed+" sealed)",entries:rows,bytes:indexBytes}];
}
