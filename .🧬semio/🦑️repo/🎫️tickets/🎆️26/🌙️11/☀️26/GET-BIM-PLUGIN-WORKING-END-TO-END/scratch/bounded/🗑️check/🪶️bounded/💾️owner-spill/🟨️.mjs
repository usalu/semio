import{closeSync,fsyncSync,ftruncateSync,fstatSync,openSync,readSync,unlinkSync,writeSync}from"node:fs";
import{createHash}from"node:crypto";

const HEADER_BYTES=8,TRAILER_BYTES=4,MAGIC=0x4f535031;
const checksum=payload=>createHash("sha1").update(payload).digest().readUInt32BE(0);

/** 💾 The finished owners of a read, spilled to one append-only segment file: `spill(name, value)` writes the JSON of the value and keeps only `{offset, length}` in memory (about 100 bytes an owner), `take(name)` reads and parses exactly one owner back. A record is `[magic u32][length u32][payload][checksum u32]`; opening an existing segment rebuilds the index by scanning and drops a torn or corrupt tail, so a worker that was killed or recycled resumes with every owner it finished. Spilling a name again replaces its entry (the old bytes are dead space until the segment is removed with the read).
 * @see ./🧪️tests/owner-spill.test.ts */
export function openOwnerSpillV1({file}){
 let descriptor=openSync(file,"a+");
 const index=new Map();let end=0,dead=0;
 {
  const size=fstatSync(descriptor).size,head=Buffer.allocUnsafe(HEADER_BYTES);
  let at=0;
  while(at+HEADER_BYTES<=size){
   readSync(descriptor,head,0,HEADER_BYTES,at);
   if(head.readUInt32BE(0)!==MAGIC)break;
   const length=head.readUInt32BE(4),total=HEADER_BYTES+length+TRAILER_BYTES;
   if(at+total>size)break;
   const body=Buffer.allocUnsafe(length+TRAILER_BYTES);readSync(descriptor,body,0,body.length,at+HEADER_BYTES);
   if(body.readUInt32BE(length)!==checksum(body.subarray(0,length)))break;
   const record=JSON.parse(body.subarray(0,length).toString("utf8"));
   const previous=index.get(record.name);if(previous!==undefined)dead+=previous.total;
   index.set(record.name,{offset:at,length,total});at+=total;
  }
  end=at;
  if(at<size){closeSync(descriptor);descriptor=openSync(file,"r+");ftruncateSync(descriptor,at);closeSync(descriptor);descriptor=openSync(file,"a+");}
 }
 const spill=(name,value)=>{
  const payload=Buffer.from(JSON.stringify({name,value}),"utf8"),record=Buffer.allocUnsafe(HEADER_BYTES+payload.length+TRAILER_BYTES);
  record.writeUInt32BE(MAGIC,0);record.writeUInt32BE(payload.length,4);payload.copy(record,HEADER_BYTES);record.writeUInt32BE(checksum(payload),HEADER_BYTES+payload.length);
  writeSync(descriptor,record,0,record.length);
  const previous=index.get(name);if(previous!==undefined)dead+=previous.total;
  index.set(name,{offset:end,length:payload.length,total:record.length});end+=record.length;
 };
 const take=name=>{
  const row=index.get(name);if(row===undefined)return undefined;
  const body=Buffer.allocUnsafe(row.length);readSync(descriptor,body,0,row.length,row.offset+HEADER_BYTES);
  return JSON.parse(body.toString("utf8")).value;
 };
 return Object.freeze({
  spill,take,
  has:name=>index.has(name),
  names:()=>[...index.keys()],
  get size(){return index.size;},
  residentBytes:()=>index.size*100,
  segmentBytes:()=>end,
  deadBytes:()=>dead,
  sync:()=>fsyncSync(descriptor),
  close:({remove=false}={})=>{try{closeSync(descriptor);}catch{}descriptor=-1;if(remove){try{unlinkSync(file);}catch{}}},
 });
}
