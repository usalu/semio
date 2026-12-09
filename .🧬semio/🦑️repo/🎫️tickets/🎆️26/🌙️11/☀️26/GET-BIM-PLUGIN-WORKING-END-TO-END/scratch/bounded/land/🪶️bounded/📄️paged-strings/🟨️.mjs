import{closeSync,fsyncSync,openSync,readSync,unlinkSync,writeSync}from"node:fs";

const FNV_OFFSET=0x811c9dc5,FNV_PRIME=0x01000193;
const hashOf=text=>{let hash=FNV_OFFSET;for(let at=0;at<text.length;at++){hash^=text.charCodeAt(at);hash=Math.imul(hash,FNV_PRIME)>>>0;}return hash>>>0;};

/** 🧵 A string table whose strings live in a file: `intern(text)` answers the id of a text (first occurrence order, the same text always the same id), `at(id)` the text again. Resident per string: 12 bytes of offsets and lengths plus about 8 bytes of open-addressing hash slots, whatever the length of the text; the text is read back through a small least-recently-used cache. Ids are dense from 0, so a column of ids is a `Uint32Array`.
 * @see ./🧪️tests/paged-strings.test.ts */
export function createPagedStringTableV1({file,cacheEntries=2048,bufferBytes=1<<20}){
 let descriptor=openSync(file,"w+");
 let offsets=new Float64Array(1024),lengths=new Uint32Array(1024),count=0,slots=new Uint32Array(2048),written=0,fill=0;
 const buffer=Buffer.allocUnsafe(bufferBytes),cache=new Map();
 const flush=()=>{if(fill===0)return;writeSync(descriptor,buffer,0,fill,written-fill);fill=0;};
 const bytesAt=(offset,length)=>{
  if(offset+length>written-fill&&fill>0){
   const out=Buffer.allocUnsafe(length);let copied=0;
   const diskEnd=written-fill;
   if(offset<diskEnd){const part=Math.min(length,diskEnd-offset);readSync(descriptor,out,0,part,offset);copied=part;}
   if(copied<length)buffer.copy(out,copied,offset+copied-diskEnd,offset+length-diskEnd);
   return out;
  }
  const out=Buffer.allocUnsafe(length);readSync(descriptor,out,0,length,offset);return out;
 };
 const at=id=>{
  if(!(id>=0&&id<count))throw new RangeError("string id out of range: "+id);
  const hit=cache.get(id);if(hit!==undefined){cache.delete(id);cache.set(id,hit);return hit;}
  const text=bytesAt(offsets[id],lengths[id]).toString("utf8");
  cache.set(id,text);if(cache.size>cacheEntries)cache.delete(cache.keys().next().value);
  return text;
 };
 const place=(hash,id)=>{let slot=hash&(slots.length-1);while(slots[slot]!==0)slot=(slot+1)&(slots.length-1);slots[slot]=id+1;};
 const grow=()=>{
  const old=slots;slots=new Uint32Array(old.length*2);
  const hashes=hashesOf;
  for(let id=0;id<count;id++)place(hashes[id],id);
 };
 let hashesOf=new Uint32Array(1024);
 const intern=text=>{
  const hash=hashOf(text);
  let slot=hash&(slots.length-1);
  while(slots[slot]!==0){const id=slots[slot]-1;if(hashesOf[id]===hash&&at(id)===text)return id;slot=(slot+1)&(slots.length-1);}
  const bytes=Buffer.from(text,"utf8");
  if(count===offsets.length){const o=new Float64Array(count*2);o.set(offsets);offsets=o;const l=new Uint32Array(count*2);l.set(lengths);lengths=l;const h=new Uint32Array(count*2);h.set(hashesOf);hashesOf=h;}
  if(bytes.length>buffer.length){flush();writeSync(descriptor,bytes,0,bytes.length,written);}
  else{if(fill+bytes.length>buffer.length)flush();bytes.copy(buffer,fill);fill+=bytes.length;}
  offsets[count]=written;lengths[count]=bytes.length;hashesOf[count]=hash;written+=bytes.length;
  const id=count++;
  if(count*2>slots.length)grow();else place(hash,id);
  return id;
 };
 return Object.freeze({
  intern,at,
  get size(){return count;},
  residentBytes:()=>offsets.byteLength+lengths.byteLength+hashesOf.byteLength+slots.byteLength+buffer.length,
  flush:()=>{flush();fsyncSync(descriptor);},
  close:({remove=false}={})=>{flush();closeSync(descriptor);descriptor=-1;if(remove){try{unlinkSync(file);}catch{}}},
 });
}
