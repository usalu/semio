/** 🧱 Diagnostic bounded records for parser-owned plain snapshot graphs. */
export function* encodeSnapshot(root: unknown, limit = 16384, signal?: AbortSignal): Generator<Uint8Array> {
 if (!Number.isInteger(limit) || limit < 128) throw new RangeError("chunk limit");
 const objects = new Map<object, number>(), strings = new Map<string, number>(), queue: object[] = [];
 let buffer = new Uint8Array(limit), used = 0;
 function* record(size: number, write: (view: DataView) => void): Generator<Uint8Array> {
  signal?.throwIfAborted();
  if (size > limit) throw new RangeError("record limit");
  if (used + size > limit) { yield buffer.subarray(0, used); buffer = new Uint8Array(limit); used = 0; }
  write(new DataView(buffer.buffer, used, size)); used += size;
 }
 function* str(value: string): Generator<Uint8Array, number> {
  const known = strings.get(value); if (known !== undefined) return known;
  const id = strings.size; strings.set(value, id);
  yield* record(9, v => {v.setUint8(0, 1); v.setUint32(1, id, true); v.setUint32(5, value.length, true)});
  const block = Math.min(2048, Math.floor((limit - 11) / 2));
  for (let offset = 0; offset < value.length; offset += block) {
   const n = Math.min(block, value.length - offset);
   yield* record(11 + n * 2, v => {v.setUint8(0, 2);v.setUint32(1,id,true);v.setUint32(5,offset,true);v.setUint16(9,n,true);for(let i=0;i<n;i++)v.setUint16(11+i*2,value.charCodeAt(offset+i),true)});
  }
  return id;
 }
 function* object(value: object): Generator<Uint8Array, number> {
  const known = objects.get(value); if (known !== undefined) return known;
  if (!Array.isArray(value) && Object.getPrototypeOf(value) !== Object.prototype && Object.getPrototypeOf(value) !== null) throw new TypeError("non-plain object");
  const id=objects.size;objects.set(value,id);queue.push(value);
  yield* record(10,v=>{v.setUint8(0,3);v.setUint32(1,id,true);v.setUint8(5,Array.isArray(value)?1:Object.getPrototypeOf(value)===null?2:0);v.setUint32(6,Array.isArray(value)?value.length:0,true)});
  return id;
 }
 if (root === null || typeof root !== "object") throw new TypeError("root must be an object");
 yield* object(root);
 for(let cursor=0;cursor<queue.length;cursor++){
  const owner=queue[cursor]!, id=objects.get(owner)!;
  if(Object.getOwnPropertySymbols(owner).length)throw new TypeError("symbol property");
  for(const key of Object.keys(owner)){
   const desc=Object.getOwnPropertyDescriptor(owner,key)!;
   if(!("value" in desc) || !desc.enumerable || !desc.writable || !desc.configurable)throw new TypeError("unsupported descriptor");
   const keyId=yield* str(key), value=desc.value;let tag:number, data=0, number=0;
   if(value===null)tag=0;else if(value===undefined)tag=1;else if(value===false)tag=2;else if(value===true)tag=3;
   else if(typeof value==="number"){tag=4;number=value}
   else if(typeof value==="string"){tag=5;data=yield* str(value)}
   else if(typeof value==="bigint"){tag=6;data=yield* str(value.toString())}
   else if(typeof value==="object"){tag=7;data=yield* object(value)}
   else throw new TypeError("unsupported value");
   yield* record(18,v=>{v.setUint8(0,4);v.setUint32(1,id,true);v.setUint32(5,keyId,true);v.setUint8(9,tag);if(tag===4)v.setFloat64(10,number,true);else v.setUint32(10,data,true)});
  }
 }
 yield* record(1,v=>v.setUint8(0,5));
 if(used)yield buffer.subarray(0,used);
}

/** 🧩 Decode only after bounded records have arrived; incomplete results are never returned. */
export async function decodeSnapshot(chunks: Iterable<Uint8Array> | AsyncIterable<Uint8Array>, options: {signal?:AbortSignal;progress?:(completed:number)=>void;yieldControl?:()=>Promise<void>} = {}): Promise<unknown> {
 const objects:any[]=[], strings:string[]=[], parts:{length:number;offset:number;chunks:string[]}[]=[];let completed=0,ended=false;
 for await(const chunk of chunks){
  options.signal?.throwIfAborted();if(ended)throw new Error("trailing data");const v=new DataView(chunk.buffer,chunk.byteOffset,chunk.byteLength);let at=0;
  const need=(n:number)=>{if(at+n>v.byteLength)throw new Error("truncated record")};
  while(at<v.byteLength){
   need(1);const type=v.getUint8(at);
   if(type===1){need(9);const id=v.getUint32(at+1,true),length=v.getUint32(at+5,true);if(id!==parts.length)throw new Error("string order");parts.push({length,offset:0,chunks:[]});if(!length)strings[id]="";at+=9}
   else if(type===2){need(11);const id=v.getUint32(at+1,true),offset=v.getUint32(at+5,true),n=v.getUint16(at+9,true);need(11+n*2);const part=parts[id];if(!part||offset!==part.offset||offset+n>part.length)throw new Error("string bounds");const units:number[]=[];for(let i=0;i<n;i++)units.push(v.getUint16(at+11+i*2,true));part.chunks.push(String.fromCharCode(...units));part.offset+=n;if(part.offset===part.length)strings[id]=part.chunks.join("");at+=11+n*2}
   else if(type===3){need(10);const id=v.getUint32(at+1,true),kind=v.getUint8(at+5),length=v.getUint32(at+6,true);if(id!==objects.length||kind>2)throw new Error("object order");objects.push(kind===1?new Array(length):kind===2?Object.create(null):{});at+=10}
   else if(type===4){need(18);const owner=v.getUint32(at+1,true),key=v.getUint32(at+5,true),tag=v.getUint8(at+9),data=v.getUint32(at+10,true);if(!objects[owner]||strings[key]===undefined||tag>7)throw new Error("property reference");let value:any;if(tag===0)value=null;else if(tag===1)value=undefined;else if(tag===2)value=false;else if(tag===3)value=true;else if(tag===4)value=v.getFloat64(at+10,true);else if(tag===5||tag===6){if(strings[data]===undefined)throw new Error("string reference");value=tag===5?strings[data]:BigInt(strings[data]!)}else{if(!objects[data])throw new Error("object reference");value=objects[data]}Object.defineProperty(objects[owner],strings[key]!,{value,enumerable:true,writable:true,configurable:true});at+=18}
   else if(type===5){if(at+1!==v.byteLength)throw new Error("trailing data");ended=true;at++}
   else throw new Error("record type");
  }
  options.progress?.(++completed);options.signal?.throwIfAborted();if(options.yieldControl)await options.yieldControl();
 }
 options.signal?.throwIfAborted();if(!ended||!objects.length||parts.some(p=>p.offset!==p.length))throw new Error("incomplete stream");return objects[0];
}
