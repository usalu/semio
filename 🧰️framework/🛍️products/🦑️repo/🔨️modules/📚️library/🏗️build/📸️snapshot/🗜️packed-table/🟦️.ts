import {Buffer} from "node:buffer";
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";

/** 🗜️ The shape of a table member: `value` is `"key":"text"|null`, `pair` is `"key":["text","text"|null]`. */
export type PackedShapeV1="value"|"pair";
/** 🗜️ A scalar member of the document's top level. */
export type PackedScalarV1=string|number|boolean|null;
export type PackedDocumentV1<Names extends string>=Readonly<{scalars:ReadonlyMap<string,PackedScalarV1>;tables:Readonly<Record<Names,PackedTableV1>>}>;

const QUOTE=34,BACKSLASH=92,COMMA=44,COLON=58,OPEN_OBJECT=123,CLOSE_OBJECT=125,OPEN_ARRAY=91,CLOSE_ARRAY=93,NONE=0xFFFFFFFF;
const ESCAPED_KEY=1,ESCAPED_FIRST=2,ESCAPED_SECOND=4,NULL_FIRST=8,NULL_SECOND=16;
const invalid=():never=>{throw refuseBuildV1("invalid","snapshot.invalid-packed-json-table");};
const fnv=(bytes:Uint8Array,from:number,to:number):number=>{let hash=0x811C9DC5;for(let at=from;at<to;at++)hash=Math.imul(hash^bytes[at]!,0x01000193);return hash>>>0;};

/** 🗜️ A JSON object of small rows held as offsets into the bytes of its file: sixteen to twenty-four bytes of index and one hash slot per row instead of a string and an array per row; text exists only while a caller reads a row.
 * @see ./🧪️tests/🟦️.ts */
export class PackedTableV1{
 readonly size:number;
 readonly #bytes:Buffer;readonly #at:Uint32Array;readonly #flags:Uint8Array;readonly #slots:Uint32Array;readonly #stride:number;readonly #escapedKeys=new Map<number,string>();
 constructor(bytes:Buffer,at:Uint32Array,flags:Uint8Array,stride:number,size:number){
  this.#bytes=bytes;this.#at=at;this.#flags=flags;this.#stride=stride;this.size=size;
  let capacity=16;while(capacity<size*2)capacity*=2;
  const slots=this.#slots=new Uint32Array(capacity),mask=capacity-1;
  for(let row=0;row<size;row++){
   const base=row*stride;let hash:number;
   if(flags[row]!&ESCAPED_KEY){const text=this.keyAt(row),raw=Buffer.from(text);this.#escapedKeys.set(row,text);hash=fnv(raw,0,raw.length);}
   else hash=fnv(bytes,at[base]!,at[base+1]!);
   let slot=hash&mask;
   while(slots[slot]!==0)slot=(slot+1)&mask;
   slots[slot]=row+1;
  }
 }
 keyAt(row:number):string{
  const base=row*this.#stride,text=this.#bytes.toString("utf8",this.#at[base]!,this.#at[base+1]!);
  return this.#flags[row]!&ESCAPED_KEY?JSON.parse('"'+text+'"') as string:text;
 }
 #column(row:number,column:0|1):string|null{
  const base=row*this.#stride+2+column*2,flag=this.#flags[row]!;
  if(column===1?flag&NULL_SECOND:flag&NULL_FIRST)return null;
  const text=this.#bytes.toString("utf8",this.#at[base]!,this.#at[base+1]!);
  return flag&(column===1?ESCAPED_SECOND:ESCAPED_FIRST)?JSON.parse('"'+text+'"') as string:text;
 }
 /** 🗜️ The text of a column of a row, null when the member is `null`. */
 valueAt(row:number,column:0|1=0):string|null{return this.#column(row,column);}
 /** 🗜️ The rows one by one as `[key, first, second]`; each row is made only while the caller visits it. */
 *rows():Generator<readonly [string,string|null,string|null]>{for(let row=0;row<this.size;row++)yield [this.keyAt(row),this.#column(row,0),this.#column(row,1)];}
 /** 🗜️ Whether a column holds `null` in any row, read from the flags alone. */
 hasNull(column:0|1):boolean{const flag=column===1?NULL_SECOND:NULL_FIRST;for(let row=0;row<this.size;row++)if(this.#flags[row]!&flag)return true;return false;}
 /** 🗜️ The row number of a key, -1 when absent. */
 find(key:string):number{
  const raw=Buffer.from(key),mask=this.#slots.length-1,bytes=this.#bytes,at=this.#at;
  let slot=fnv(raw,0,raw.length)&mask;
  for(let held=this.#slots[slot]!;held!==0;held=this.#slots[slot]!){
   const row=held-1;
   if(this.#flags[row]!&ESCAPED_KEY){if(this.#escapedKeys.get(row)===key)return row;}
   else{
    const base=row*this.#stride,from=at[base]!;
    if(at[base+1]!-from===raw.length){let index=0;while(index<raw.length&&bytes[from+index]===raw[index])index++;if(index===raw.length)return row;}
   }
   slot=(slot+1)&mask;
  }
  return -1;
 }
 /** 🗜️ The keys whose last `/` separated segment is one of `names`, found on the raw bytes so no other key becomes a string. */
 keysWithBasename(names:readonly string[]):string[]{
  const tails=names.map(name=>Buffer.from(name)),found:string[]=[],bytes=this.#bytes;
  for(let row=0;row<this.size;row++){
   if(this.#flags[row]!&ESCAPED_KEY){const key=this.keyAt(row);if(names.includes(key.slice(key.lastIndexOf("/")+1)))found.push(key);continue;}
   const base=row*this.#stride,from=this.#at[base]!,to=this.#at[base+1]!;
   for(const tail of tails){
    const start=to-tail.length;
    if(start<from||start>from&&bytes[start-1]!==47)continue;
    let index=0;while(index<tail.length&&bytes[start+index]===tail[index])index++;
    if(index===tail.length){found.push(this.keyAt(row));break;}
   }
  }
  return found;
 }
 /** 🗜️ A read-only map view of one column; the key set is the table's. */
 column(column:0|1=0):ReadonlyMap<string,string|null>{return new PackedColumnV1(this,column,(row,at)=>this.#column(row,at));}
}

class PackedColumnV1 implements ReadonlyMap<string,string|null>{
 readonly table: PackedTableV1;
 readonly index: 0|1;
 readonly read: (row:number,column:0|1)=>string|null;
 constructor(table:PackedTableV1,index:0|1,read:(row:number,column:0|1)=>string|null){ this.table=table;this.index=index;this.read=read;}
 get size():number{return this.table.size;}
 get(key:string):string|null|undefined{const row=this.table.find(key);return row<0?undefined:this.read(row,this.index);}
 has(key:string):boolean{return this.table.find(key)>=0;}
 *keys():MapIterator<string>{for(let row=0;row<this.table.size;row++)yield this.table.keyAt(row);}
 *values():MapIterator<string|null>{for(let row=0;row<this.table.size;row++)yield this.read(row,this.index);}
 *entries():MapIterator<[string,string|null]>{for(let row=0;row<this.table.size;row++)yield [this.table.keyAt(row),this.read(row,this.index)];}
 forEach(visit:(value:string|null,key:string,map:ReadonlyMap<string,string|null>)=>void):void{for(let row=0;row<this.table.size;row++)visit(this.read(row,this.index),this.table.keyAt(row),this);}
 [Symbol.iterator]():MapIterator<[string,string|null]>{return this.entries();}
 get [Symbol.toStringTag]():string{return "PackedColumn";}
}

class ScannerV1{
 at=0;from=0;to=0;escaped=false;
 readonly bytes: Buffer;
 constructor(bytes:Buffer){ this.bytes=bytes;}
 space():void{const bytes=this.bytes;while(this.at<bytes.length){const byte=bytes[this.at]!;if(byte===32||byte===10||byte===13||byte===9)this.at++;else break;}}
 expect(byte:number):void{this.space();if(this.bytes[this.at]!==byte)invalid();this.at++;}
 peek():number{this.space();return this.bytes[this.at]??invalid();}
 string():void{
  this.expect(QUOTE);
  const bytes=this.bytes,from=this.at,length=bytes.length;let escaped=false,at=from;
  for(;at<length;at++){
   const byte=bytes[at]!;
   if(byte===QUOTE){this.at=at+1;this.from=from;this.to=at;this.escaped=escaped;return;}
   if(byte===BACKSLASH){escaped=true;at++;}
  }
  invalid();
 }
 nullOrString(row:number,flags:Uint8Array,nullFlag:number,escapedFlag:number):void{
  if(this.peek()===110){if(this.bytes.toString("latin1",this.at,this.at+4)!=="null")invalid();this.at+=4;flags[row]!|=nullFlag;this.from=0;this.to=0;return;}
  this.string();if(this.escaped)flags[row]!|=escapedFlag;
 }
 skip():void{
  const byte=this.peek();
  if(byte===QUOTE){this.string();return;}
  if(byte===OPEN_OBJECT||byte===OPEN_ARRAY){
   let depth=0;
   for(;;){
    const next=this.peek();
    if(next===QUOTE){this.string();continue;}
    this.at++;
    if(next===OPEN_OBJECT||next===OPEN_ARRAY)depth++;
    else if(next===CLOSE_OBJECT||next===CLOSE_ARRAY){depth--;if(depth===0)return;}
   }
  }
  const bytes=this.bytes;
  while(this.at<bytes.length&&bytes[this.at]!==COMMA&&bytes[this.at]!==CLOSE_OBJECT)this.at++;
 }
 scalar():PackedScalarV1|undefined{
  const byte=this.peek();
  if(byte===QUOTE){this.string();const text=this.bytes.toString("utf8",this.from,this.to);return this.escaped?JSON.parse('"'+text+'"') as string:text;}
  if(byte===OPEN_OBJECT||byte===OPEN_ARRAY)return undefined;
  const from=this.at;this.skip();
  return JSON.parse(this.bytes.toString("latin1",from,this.at)) as PackedScalarV1;
 }
}

function readTable(scanner:ScannerV1,shape:PackedShapeV1):PackedTableV1{
 const bytes=scanner.bytes,stride=shape==="pair"?6:4,capacity=Math.max(16,Math.ceil(bytes.length/(shape==="pair"?96:80)));
 let at=new Uint32Array(capacity*stride),flags=new Uint8Array(capacity),size=0;
 scanner.expect(OPEN_OBJECT);
 if(scanner.peek()===CLOSE_OBJECT){scanner.at++;return new PackedTableV1(bytes,at,flags,stride,0);}
 for(;;){
  if(size===flags.length){const grown=new Uint32Array(at.length*2);grown.set(at);at=grown;const more=new Uint8Array(flags.length*2);more.set(flags);flags=more;}
  scanner.string();const base=size*stride;
  if(scanner.escaped)flags[size]!|=ESCAPED_KEY;
  at[base]=scanner.from;at[base+1]=scanner.to;
  scanner.expect(COLON);
  if(shape==="pair"){
   scanner.expect(OPEN_ARRAY);
   scanner.string();if(scanner.escaped)flags[size]!|=ESCAPED_FIRST;at[base+2]=scanner.from;at[base+3]=scanner.to;
   scanner.expect(COMMA);
   scanner.nullOrString(size,flags,NULL_SECOND,ESCAPED_SECOND);at[base+4]=scanner.from;at[base+5]=scanner.to;
   scanner.expect(CLOSE_ARRAY);
  }else{
   scanner.nullOrString(size,flags,NULL_FIRST,ESCAPED_FIRST);at[base+2]=scanner.from;at[base+3]=scanner.to;
  }
  size++;
  const next=scanner.peek();scanner.at++;
  if(next===CLOSE_OBJECT)break;
  if(next!==COMMA)invalid();
 }
 return new PackedTableV1(bytes,at.slice(0,size*stride),flags.slice(0,size),stride,size);
}

/** 🗜️ Reads a JSON object document: the named members become packed tables, every other string, number, boolean or null member a scalar, anything else is skipped without being held; the bytes stay the table's only storage.
 * @see ./🧪️tests/🟦️.ts */
export function packedDocumentV1<Names extends string>(bytes:Buffer,tables:Readonly<Record<Names,PackedShapeV1>>):PackedDocumentV1<Names>{
 if(bytes.length>=NONE)invalid();
 const scanner=new ScannerV1(bytes),scalars=new Map<string,PackedScalarV1>(),found:Partial<Record<Names,PackedTableV1>>={};
 scanner.expect(OPEN_OBJECT);
 if(scanner.peek()!==CLOSE_OBJECT)for(;;){
  scanner.string();const name=JSON.parse('"'+bytes.toString("utf8",scanner.from,scanner.to)+'"') as string;
  scanner.expect(COLON);
  if(Object.hasOwn(tables,name)){if(Object.hasOwn(found,name))invalid();found[name as Names]=readTable(scanner,tables[name as Names]);}
  else{const value=scanner.scalar();if(value===undefined)scanner.skip();else scalars.set(name,value);}
  const next=scanner.peek();scanner.at++;
  if(next===CLOSE_OBJECT)break;
  if(next!==COMMA)invalid();
 }
 scanner.space();if(scanner.at!==bytes.length)invalid();
 for(const name of Object.keys(tables))if(!Object.hasOwn(found,name))invalid();
 return {scalars,tables:found as Record<Names,PackedTableV1>};
}
