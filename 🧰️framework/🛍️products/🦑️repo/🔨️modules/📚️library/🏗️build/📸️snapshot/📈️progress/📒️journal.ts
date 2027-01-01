import {appendFileSync,closeSync,createReadStream,openSync} from "node:fs";

export type SnapshotProgressRowV1=readonly [string,string,string|null,string];

/** 📒️ Appends verified copy records through one descriptor owned by the active capture batch sequence. */
export async function withSnapshotProgressJournalV1<T>(path:string|undefined,run:(append?: (row:SnapshotProgressRowV1)=>void)=>Promise<T>):Promise<T>{
 if(path===undefined)return run();
 let file:number|undefined;
 try{
  return await run(row=>{
   file??=openSync(path,"a");
   appendFileSync(file,JSON.stringify(row)+"\n");
  });
 }finally{
  if(file!==undefined)closeSync(file);
 }
}

function snapshotProgressRowV1(line:string):SnapshotProgressRowV1|undefined{
 try{
  const row:unknown=JSON.parse(line);
  if(!Array.isArray(row)||row.length!==4)return;
  const [file,print,hash,written]=row;
  if(typeof file!=="string"||typeof print!=="string"||typeof written!=="string"||(hash!==null&&typeof hash!=="string"))return;
  if(file.includes("\0")||file.split("/").some(part=>part===""||part==="."||part===".."))return;
  return [file,print,hash,written];
 }catch{return undefined;}
}

/** 📖️ Streams valid copy records in journal order, including repeated paths, without retaining prior rows. */
export async function* snapshotProgressRowsV1(path:string,signal?:AbortSignal):AsyncGenerator<SnapshotProgressRowV1>{
 const parts:string[]=[];
 signal?.throwIfAborted();
 for await(const chunk of createReadStream(path,{encoding:"utf8",signal})){
  signal?.throwIfAborted();
  let start=0,end:number;
  while((end=chunk.indexOf("\n",start))!==-1){
   const tail=chunk.slice(start,end);
   const line=parts.length?parts.join("")+tail:tail;
   parts.length=0;
   start=end+1;
   const row=snapshotProgressRowV1(line);
   if(row){yield row;signal?.throwIfAborted();}
  }
  if(start<chunk.length)parts.push(chunk.slice(start));
 }
 signal?.throwIfAborted();
 if(parts.length){
  const row=snapshotProgressRowV1(parts.join(""));
  if(row){yield row;signal?.throwIfAborted();}
 }
}

/** 🔃️ Feeds valid journal rows to a caller, distinguishing a read failure from a receiving store failure. */
export async function snapshotReplayProgressV1(path:string,accept:(row:SnapshotProgressRowV1)=>void,signal?:AbortSignal):Promise<boolean>{
 const rows=snapshotProgressRowsV1(path,signal);
 try{
  for(;;){
   const next=await rows.next().catch(()=>{
    signal?.throwIfAborted();
    return undefined;
   });
   if(next===undefined)return false;
   if(next.done)return true;
   accept(next.value);
  }
 }finally{await rows.return(undefined);}
}
