/** 🧱 Diagnostic depth-first transferable records for plain native graphs. */
export function* encodeSnapshot(root: unknown, limit=16384, signal?:AbortSignal):Generator<Uint8Array>{
 if(!Number.isInteger(limit)||limit<128)throw new RangeError("chunk limit");
 const objects=new Map<object,number>(),strings=new Map<string,number>(),stack:{value:object;keys:string[];index:number}[]=[];
 let buffer=new Uint8Array(limit),used=0;
 function* record(size:number,write:(v:DataView)=>void):Generator<Uint8Array>{signal?.throwIfAborted();if(size>limit)throw new RangeError("record limit");if(used+size>limit){yield buffer.subarray(0,used);buffer=new Uint8Array(limit);used=0}write(new DataView(buffer.buffer,used,size));used+=size}
 function* str(value:string):Generator<Uint8Array,number>{const existing=strings.get(value);if(existing!==undefined)return existing;const id=strings.size;strings.set(value,id);yield* record(5,v=>{v.setUint8(0,1);v.setUint32(1,value.length,true)});const block=Math.min(2048,Math.floor((limit-3)/2));for(let offset=0;offset<value.length;offset+=block){const n=Math.min(block,value.length-offset);yield* record(3+n*2,v=>{v.setUint8(0,2);v.setUint16(1,n,true);for(let i=0;i<n;i++)v.setUint16(3+i*2,value.charCodeAt(offset+i),true)})}return id}
 function* value(input:any):Generator<Uint8Array>{let type:number,data=0,num=0;
  if(input===null)type=3;else if(input===undefined)type=4;else if(input===false)type=5;else if(input===true)type=6;else if(typeof input==="number"){type=7;num=input}else if(typeof input==="string"){type=8;data=yield* str(input)}else if(typeof input==="bigint"){type=9;data=yield* str(input.toString())}else if(typeof input==="object"){
   const known=objects.get(input);if(known!==undefined){type=10;data=known}else{if(!Array.isArray(input)&&Object.getPrototypeOf(input)!==Object.prototype&&Object.getPrototypeOf(input)!==null)throw new TypeError("non-plain object");if(Object.getOwnPropertySymbols(input).length)throw new TypeError("symbol property");objects.set(input,objects.size);type=Array.isArray(input)?12:Object.getPrototypeOf(input)===null?13:11;data=Array.isArray(input)?input.length:0;stack.push({value:input,keys:Object.keys(input),index:0})}
  }else throw new TypeError("unsupported value");
  const size=type===7?9:type===8||type===9||type===10||type===12?5:1;
  yield* record(size,v=>{v.setUint8(0,type);if(type===7)v.setFloat64(1,num,true);else if(size===5)v.setUint32(1,data,true)});
 }
 if(root===null||typeof root!=="object")throw new TypeError("root must be an object");yield* value(root);
 while(stack.length){const frame=stack[stack.length-1]!;if(frame.index===frame.keys.length){stack.pop();yield* record(1,v=>v.setUint8(0,15));continue}const key=frame.keys[frame.index++]!,desc=Object.getOwnPropertyDescriptor(frame.value,key)!;if(!("value" in desc)||!desc.enumerable||!desc.writable||!desc.configurable)throw new TypeError("unsupported descriptor");const keyId=yield* str(key);yield* record(5,v=>{v.setUint8(0,14);v.setUint32(1,keyId,true)});yield* value(desc.value)}
 yield* record(1,v=>v.setUint8(0,16));if(used)yield buffer.subarray(0,used);
}

/** 🧩 Decode bounded records without exposing partial graphs. */
export async function decodeSnapshot(chunks:Iterable<Uint8Array>|AsyncIterable<Uint8Array>,options:{signal?:AbortSignal;progress?:(completed:number)=>void;yieldControl?:()=>Promise<void>}={}):Promise<unknown>{
 const objects:any[]=[],strings:string[]=[],stack:{value:any;key?:string}[]=[];let root:any,current:{length:number;offset:number;chunks:string[]}|undefined,completed=0,ended=false;
 function attach(value:any){if(!stack.length){if(root!==undefined)throw Error("multiple roots");root=value;return}const frame=stack[stack.length-1]!;if(frame.key===undefined)throw Error("missing key");Object.defineProperty(frame.value,frame.key,{value,enumerable:true,writable:true,configurable:true});frame.key=undefined}
 for await(const chunk of chunks){options.signal?.throwIfAborted();if(ended)throw Error("trailing data");const v=new DataView(chunk.buffer,chunk.byteOffset,chunk.byteLength);let at=0;const need=(n:number)=>{if(at+n>v.byteLength)throw Error("truncated record")};
  while(at<v.byteLength){need(1);const type=v.getUint8(at);
   if(type===1){need(5);if(current)throw Error("incomplete string");const length=v.getUint32(at+1,true);if(length)current={length,offset:0,chunks:[]};else strings.push("");at+=5}
   else if(type===2){need(3);const n=v.getUint16(at+1,true);need(3+2*n);if(!current||!n||current.offset+n>current.length)throw Error("string bounds");const units:number[]=[];for(let i=0;i<n;i++)units.push(v.getUint16(at+3+i*2,true));current.chunks.push(String.fromCharCode(...units));current.offset+=n;if(current.offset===current.length){strings.push(current.chunks.join(""));current=undefined}at+=3+2*n}
   else if(type>=3&&type<=13){let value:any;const size=type===7?9:type===8||type===9||type===10||type===12?5:1;need(size);const data=size===5?v.getUint32(at+1,true):0;if(type===3)value=null;else if(type===4)value=undefined;else if(type===5)value=false;else if(type===6)value=true;else if(type===7)value=v.getFloat64(at+1,true);else if(type===8||type===9){if(strings[data]===undefined)throw Error("string reference");value=type===8?strings[data]:BigInt(strings[data]!)}else if(type===10){if(!objects[data])throw Error("object reference");value=objects[data]}else value=type===12?new Array(data):type===13?Object.create(null):{};attach(value);if(type>=11){objects.push(value);stack.push({value})}at+=size}
   else if(type===14){need(5);const key=strings[v.getUint32(at+1,true)],frame=stack[stack.length-1];if(key===undefined||!frame||frame.key!==undefined)throw Error("key reference");frame.key=key;at+=5}
   else if(type===15){const frame=stack.pop();if(!frame||frame.key!==undefined)throw Error("stack");at++}
   else if(type===16){if(at+1!==v.byteLength||stack.length||current)throw Error("incomplete stream");ended=true;at++}
   else throw Error("record type");
  }
  options.progress?.(++completed);options.signal?.throwIfAborted();if(options.yieldControl)await options.yieldControl();
 }
 options.signal?.throwIfAborted();if(!ended||!objects.length||current||stack.length)throw Error("incomplete stream");return root;
}
