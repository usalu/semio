import type {DeclarationV1} from "../../🪢️slots/🟦️.ts";
import type {RemoteCacheMetaV1} from "../🏷️retention/🟦️.ts";
import type {StalenessVerdictV1} from "../🏷️retention/🍂️staleness/🟦️.ts";
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";

const DIGEST=/^[0-9a-f]{64}$/u,WIDTH=32,NONE=-1;

const spread=(bytes:Buffer,offset:number):number=>{let hash=0;for(let at=0;at<WIDTH;at+=4)hash=Math.imul(hash^bytes.readUInt32LE(offset+at),0x9e3779b1)>>>0;return hash^(hash>>>15);};
const grownFloat=(array:Float64Array,length:number,fill:number):Float64Array<ArrayBuffer>=>{const next=new Float64Array(length).fill(fill);next.set(array);return next;};
const grownInt=(array:Int32Array,length:number,fill:number):Int32Array<ArrayBuffer>=>{const next=new Int32Array(length).fill(fill);next.set(array);return next;};
const grownByte=(array:Uint8Array,length:number):Uint8Array<ArrayBuffer>=>{const next=new Uint8Array(length);next.set(array);return next;};

/** 🅿️ Where the ids freed during a pass wait: a pass is a token, an id freed while a pass is open is stamped and given out again as soon as every pass that was open when it was freed has ended (the passes that began after it can never hold it), so overlapping passes delay the reuse of an id by the length of the passes older than its freeing and never pin every id freed since the first of them, which would grow the columns, the keys and the digest bytes with every put for as long as one pass is always open.
 * @see ./🧪️tests/🧠️overlapping-passes/🟦️.ts */
class RemoteCacheParkingV1{
 private serial=0;
 private readonly open=new Set<number>();
 private ids:number[]=[];
 private stamps:number[]=[];
 private head=0;
 begin():number{const token=++this.serial;this.open.add(token);return token;}
 end(token:number):void{this.open.delete(token);}
 get paused():boolean{return this.open.size>0;}
 get size():number{return this.ids.length-this.head;}
 park(id:number):void{this.ids.push(id);this.stamps.push(++this.serial);}
 drain(give:(id:number)=>void):void{
  const oldest:number=this.open.values().next().value??Infinity;
  while(this.head<this.ids.length&&this.stamps[this.head]!<oldest)give(this.ids[this.head++]!);
  if(this.head===this.ids.length){this.ids=[];this.stamps=[];this.head=0;}
  else if(this.head>4096&&this.head*2>this.ids.length){this.ids=this.ids.slice(this.head);this.stamps=this.stamps.slice(this.head);this.head=0;}
 }
}

/** 🔢️ The SHA-256 digests of one index, each held once as 32 raw bytes under a small integer id: an open-addressing table (every word of the digest spreads its home, so digests that share a prefix never pile up) finds the id of a hex digest without allocating, a use count frees the id when nothing names the digest any more, and per id the table keeps the size of the blob (`-1` until it was measured; a content-addressed blob never changes size) and how many reference lists of entries name it. A name that is no lowercase SHA-256 hex digest (a slot or toolchain a test or an old client wrote) gets an id of the same space and is held as text. Ids freed while a pass holds the table are parked and reused only after the last hold ends, so a pass that copied ids never reads the digest of another blob under an old id.
 * @see ./🧪️tests/🟦️.ts */
export class RemoteCacheDigestTableV1{
 private raw=Buffer.alloc(WIDTH*1024);
 private uses=new Int32Array(1024);
 private sizes=new Float64Array(1024).fill(NONE);
 private holders=new Int32Array(1024);
 private slots=new Int32Array(2048).fill(NONE);
 private readonly free:number[]=[];
 private readonly parking=new RemoteCacheParkingV1();
 private readonly scratch=Buffer.alloc(WIDTH);
 private readonly textIds=new Map<string,number>();
 private readonly texts=new Map<number,string>();
 private top=0;
 private live=0;
 private home(id:number):number{return spread(this.raw,id*WIDTH)&(this.slots.length-1);}
 private parse(hex:string):boolean{return hex.length===64&&this.scratch.write(hex,0,WIDTH,"hex")===WIDTH;}
 private locate():number{
  const mask=this.slots.length-1;let at=spread(this.scratch,0)&mask;
  for(;;){const id=this.slots[at]!;if(id===NONE||this.scratch.compare(this.raw,id*WIDTH,id*WIDTH+WIDTH)===0)return at;at=(at+1)&mask;}
 }
 private rehash(length:number):void{
  this.slots=new Int32Array(length).fill(NONE);const mask=length-1;
  for(let id=0;id<this.top;id++){if(this.uses[id]===0||this.texts.has(id))continue;let at=this.home(id);while(this.slots[at]!==NONE)at=(at+1)&mask;this.slots[at]=id;}
 }
 private unlink(id:number):void{
  const mask=this.slots.length-1;let hole=this.home(id);while(this.slots[hole]!==id)hole=(hole+1)&mask;
  this.slots[hole]=NONE;
  for(let next=(hole+1)&mask;this.slots[next]!==NONE;next=(next+1)&mask){
   const moved=this.slots[next]!,want=this.home(moved);
   if((next>hole&&(want<=hole||want>next))||(next<hole&&want<=hole&&want>next)){this.slots[hole]=moved;this.slots[next]=NONE;hole=next;}
  }
 }
 private allocate():number{
  const reused=this.free.pop();if(reused!==undefined)return reused;
  if(this.top===this.uses.length){const length=this.uses.length*2,raw=Buffer.alloc(length*WIDTH);this.raw.copy(raw);this.raw=raw;this.uses=grownInt(this.uses,length,0);this.sizes=grownFloat(this.sizes,length,NONE);this.holders=grownInt(this.holders,length,0);}
  return this.top++;
 }
 /** 🔎️ The id of a name the table holds, or `-1`. */
 find(hex:string):number{if(!DIGEST.test(hex))return this.textIds.get(hex)??NONE;this.parse(hex);return this.slots[this.locate()]!;}
 /** 📥️ The id of a name, added when new; counts one use that `release` gives back. */
 intern(hex:string):number{
  if(!DIGEST.test(hex)){
   const known=this.textIds.get(hex);if(known!==undefined){this.uses[known]!++;return known;}
   const id=this.allocate();this.textIds.set(hex,id);this.texts.set(id,hex);this.uses[id]=1;this.sizes[id]=NONE;this.holders[id]=0;this.live++;return id;
  }
  this.parse(hex);let at=this.locate();const known=this.slots[at]!;if(known!==NONE){this.uses[known]!++;return known;}
  if((this.live+1)*2>this.slots.length){this.rehash(this.slots.length*2);at=this.locate();}
  const id=this.allocate();this.texts.delete(id);this.scratch.copy(this.raw,id*WIDTH);this.uses[id]=1;this.sizes[id]=NONE;this.holders[id]=0;this.slots[at]=id;this.live++;return id;
 }
 /** 🫴️ Whether an id names a digest now (a freed id, parked or not, does not). */
 held(id:number):boolean{return id>=0&&id<this.top&&this.uses[id]!>0;}
 /** ➕️ Counts one more use of an id the table holds. */
 retain(id:number):number{this.uses[id]!++;return id;}
 /** ➖️ Gives back one use; the last one frees the id (parked while a pass holds the table). */
 release(id:number):void{
  if(--this.uses[id]!>0)return;
  const text=this.texts.get(id);if(text===undefined)this.unlink(id);else this.textIds.delete(text);
  this.live--;this.holders[id]=0;
  if(this.parking.paused)this.parking.park(id);else this.free.push(id);
 }
 /** 🔤️ The name of an id: its hex digest, or the text it was interned as. */
 hex(id:number):string{return this.texts.size>0&&this.texts.has(id)?this.texts.get(id)!:this.raw.toString("hex",id*WIDTH,id*WIDTH+WIDTH);}
 /** 📏️ The measured size of the blob of an id, `-1` while unknown. */
 size(id:number):number{return this.sizes[id]!;}
 /** 🧭️ Records the size of the blob of an id. */
 measured(id:number,bytes:number):void{this.sizes[id]=bytes;}
 /** 🔗️ How many reference lists of entries name the digest. */
 referencedBy(id:number):number{return this.holders[id]!;}
 /** 🪪️ Adds to how many reference lists of entries name the digest. */
 reference(id:number,delta:number):void{this.holders[id]!+=delta;}
 /** ⏸️ Begins a pass: the ids freed from now on are parked until this pass and every pass older than their freeing ended; answers the token of the pass. */
 pause():number{return this.parking.begin();}
 /** ▶️ Ends the pass of a token; the parked ids no open pass can hold become reusable. */
 resume(token:number):void{this.parking.end(token);this.parking.drain(id=>this.free.push(id));}
 /** 🧮️ How many digests the table holds. */
 get count():number{return this.live;}
 /** 🎟️ One more than the highest id ever handed out (the length a per-id array needs). */
 get extent():number{return this.top;}
 /** 💾️ The bytes the table occupies. */
 get bytes():number{return this.raw.byteLength+this.uses.byteLength+this.sizes.byteLength+this.holders.byteLength+this.slots.byteLength+(this.free.length+this.parking.size)*8+this.texts.size*160;}
}

/** 📎️ Digests of one {@link RemoteCacheDigestTableV1} held by id with a value each (the blobs a store follows for its pins: put and not yet pinned, superseded until a time, adopted, released, pinned): every member counts one use of its id, so the id never names another digest while the map holds it, and a member costs one entry of a `Map` of small integers instead of a 64-character string.
 * @see ./🧪️tests/🟦️.ts */
export class RemoteCacheDigestMapV1<V=true>{
 private readonly table:RemoteCacheDigestTableV1;
 private readonly values=new Map<number,V>();
 constructor(table:RemoteCacheDigestTableV1){this.table=table;}
 /** 🧲️ Holds a digest named by its hex text; answers its id. */
 add(hex:string,value:V):number{const id=this.table.intern(hex);if(this.values.has(id))this.table.release(id);this.values.set(id,value);return id;}
 /** 🪝️ Holds a digest named by an id; an id freed meanwhile is taken in again by its text (under the id the table gives it now). */
 set(id:number,value:V):void{if(this.values.has(id)){this.values.set(id,value);return;}if(!this.table.held(id)){this.add(this.table.hex(id),value);return;}this.table.retain(id);this.values.set(id,value);}
 get(id:number):V|undefined{return this.values.get(id);}
 has(id:number):boolean{return this.values.has(id);}
 /** 🧷️ Whether the map holds the digest of a hex text. */
 holds(hex:string):boolean{const id=this.table.find(hex);return id>=0&&this.values.has(id);}
 /** 📍️ Lets one digest go. */
 delete(id:number):boolean{if(!this.values.delete(id))return false;this.table.release(id);return true;}
 /** 🧽️ Lets every digest go. */
 clear():void{for(const id of this.values.keys())this.table.release(id);this.values.clear();}
 get size():number{return this.values.size;}
 ids():IterableIterator<number>{return this.values.keys();}
 entries():IterableIterator<[number,V]>{return this.values.entries();}
 /** 🗝️ The hex digests the map holds. */
 hexes():string[]{return Array.from(this.values.keys(),id=>this.table.hex(id));}
}

/** 🧿️ Interned texts (the workspace paths of declared sources) under small integer ids with a use count, freed like the digests of {@link RemoteCacheDigestTableV1}. */
export class RemoteCacheTextTableV1{
 private readonly ids=new Map<string,number>();
 private readonly texts:(string|undefined)[]=[];
 private uses=new Int32Array(256);
 private readonly free:number[]=[];
 private readonly parking=new RemoteCacheParkingV1();
 private characters=0;
 /** 🔮️ The id of a text, added when new; counts one use. */
 intern(text:string):number{
  const known=this.ids.get(text);if(known!==undefined){this.uses[known]!++;return known;}
  const id=this.free.pop()??this.texts.length;if(id>=this.uses.length)this.uses=grownInt(this.uses,this.uses.length*2,0);
  this.texts[id]=text;this.ids.set(text,id);this.uses[id]=1;this.characters+=text.length;return id;
 }
 /** 🪐️ Gives back one use; the last one frees the id (parked while held). */
 release(id:number):void{if(--this.uses[id]!>0)return;const text=this.texts[id]!;this.ids.delete(text);this.characters-=text.length;if(this.parking.paused)this.parking.park(id);else this.free.push(id);}
 /** 🌡️ The text of an id. */
 text(id:number):string{return this.texts[id]!;}
 /** 🧬️ One more than the highest id ever handed out. */
 get extent():number{return this.texts.length;}
 /** 🪵️ Whether an id names a text in use. */
 used(id:number):boolean{return this.uses[id]!>0;}
 pause():number{return this.parking.begin();}
 resume(token:number):void{this.parking.end(token);this.parking.drain(id=>this.free.push(id));}
 get bytes():number{return this.uses.byteLength+this.texts.length*8+this.ids.size*48+this.characters*2;}
}

/** 🗂️ The keyspace of an index row: an action result, a content blob, an Nx archive or a key outside the layout of a store. */
export const REMOTE_CACHE_INDEX_KEYSPACES_V1=Object.freeze(["ac","cas","nx","other"] as const);

const KINDS:readonly DeclarationV1["kind"][]=["rust-unit","build-script-run","stage-output","graph","input-manifest"];
const VERDICTS=[undefined,{state:"live"},{state:"grace"},undefined,{state:"unreached",reason:"unreached",detail:"no live consumer"},{state:"undeclared"}] as const;
const STATES:Readonly<Record<StalenessVerdictV1["state"],number>>={live:1,grace:2,stale:3,unreached:4,undeclared:5};
const META=1,KNOWN=2,UNITS=4,ALIVE=8;

/** ⚓️ One open pass of an index: the tokens of its rows, digests and paths. */
export type RemoteCacheIndexPassV1=Readonly<{rows:number;digests:number;paths:number}>;

/** 🧾️ What an index row holds besides its key, size and use: when its sidecar stored or claimed it, its slot, the blobs it references and its declaration; the form of {@link RemoteCacheMetaV1} the index takes in. */
export type RemoteCacheIndexEntryV1=Readonly<{slot?:string;storedAt:number;refs:readonly string[];declaration?:DeclarationV1|undefined}>;

/** 🍃️ The in-memory index of one store, compact by design: a row per stored value (its key once, as the key of one map) with typed columns for size, last use, the time its sidecar stored it, when this process wrote it, its keyspace and namespace, its declared kind and its staleness verdict; the slot, the toolchain, its own name, the blobs it references, the files it consumed and the units it named are digest ids of one {@link RemoteCacheDigestTableV1}, the source paths ids of one {@link RemoteCacheTextTableV1}, all lists of a row one run in a shared `Int32Array` arena; the entries of one slot are a chain through two columns. A parsed sidecar took 2.5 KB and 19 heap cells (measured on 60 000 sidecars of the fleet cache); a row takes its key and about 150 bytes of columns and arena, nothing per row is a JavaScript object. `pause` and `resume` bracket a pass that keeps row or digest ids across an `await`: rows removed meanwhile keep their key and columns and no id is reused until the pass ends.
 * @see ./🧪️tests/🟦️.ts */
export class RemoteCacheIndexV1{
 readonly digests=new RemoteCacheDigestTableV1();
 readonly paths=new RemoteCacheTextTableV1();
 private readonly byKey=new Map<string,number>();
 private readonly names:(string|undefined)[]=[];
 private readonly spaces=new Map<string,number>();
 private readonly spaceNames:string[]=[];
 private readonly heads=new Map<number,number>();
 private readonly causes=new Map<number,StalenessVerdictV1>();
 private readonly free:number[]=[];
 private readonly parking=new RemoteCacheParkingV1();
 private capacity=0;
 private top=0;
 private sizes=new Float64Array(0);
 private used=new Float64Array(0);
 private stored=new Float64Array(0);
 private written=new Float64Array(0);
 private slot=new Int32Array(0);
 private self=new Int32Array(0);
 private toolchain=new Int32Array(0);
 private at=new Int32Array(0);
 private counts=new Int32Array(0);
 private next=new Int32Array(0);
 private previous=new Int32Array(0);
 private space=new Int32Array(0);
 private keyspace=new Uint8Array(0);
 private kind=new Uint8Array(0);
 private verdicts=new Uint8Array(0);
 private flags=new Uint8Array(0);
 private arena=new Int32Array(4096);
 private filled=0;
 private holes=0;
 private keyCharacters=0;
 private total=0;
 private metas=0;

 private grow():void{
  const length=Math.max(1024,this.capacity*2);
  this.sizes=grownFloat(this.sizes,length,0);this.used=grownFloat(this.used,length,0);this.stored=grownFloat(this.stored,length,Number.NaN);this.written=grownFloat(this.written,length,Number.NaN);
  this.slot=grownInt(this.slot,length,NONE);this.self=grownInt(this.self,length,NONE);this.toolchain=grownInt(this.toolchain,length,NONE);this.at=grownInt(this.at,length,0);this.counts=grownInt(this.counts,length*4,0);this.next=grownInt(this.next,length,NONE);this.previous=grownInt(this.previous,length,NONE);this.space=grownInt(this.space,length,0);
  this.keyspace=grownByte(this.keyspace,length);this.kind=grownByte(this.kind,length);this.verdicts=grownByte(this.verdicts,length);this.flags=grownByte(this.flags,length);
  this.capacity=length;
 }
 private reserve(length:number):number{
  if(this.filled+length>this.arena.length){
   if(this.holes*2>this.filled)this.compact(length);
   if(this.filled+length>this.arena.length){const next=new Int32Array(Math.max(this.arena.length*2,this.filled+length));next.set(this.arena.subarray(0,this.filled));this.arena=next;}
  }
  const start=this.filled;this.filled+=length;return start;
 }
 private compact(extra:number):void{
  const next=new Int32Array(Math.max(4096,(this.filled-this.holes+extra)*2));let filled=0;
  for(let row=0;row<this.top;row++){if((this.flags[row]!&ALIVE)===0)continue;const length=this.listLength(row);next.set(this.arena.subarray(this.at[row]!,this.at[row]!+length),filled);this.at[row]=filled;filled+=length;}
  this.arena=next;this.filled=filled;this.holes=0;
 }
 private listLength(row:number):number{const base=row*4;return Math.max(0,this.counts[base]!)+this.counts[base+1]!+this.counts[base+2]!+2*this.counts[base+3]!;}
 private chainKey(row:number):number{return this.slot[row]!*65536+this.space[row]!;}
 private unchain(row:number):void{
  if(this.slot[row]===NONE)return;
  const before=this.previous[row]!,after=this.next[row]!;
  if(before===NONE){if(after===NONE)this.heads.delete(this.chainKey(row));else this.heads.set(this.chainKey(row),after);}else this.next[before]=after;
  if(after!==NONE)this.previous[after]=before;
  this.next[row]=NONE;this.previous[row]=NONE;
 }
 private chain(row:number):void{const key=this.chainKey(row),head=this.heads.get(key);this.previous[row]=NONE;this.next[row]=head??NONE;if(head!==undefined)this.previous[head]=row;this.heads.set(key,row);}
 private dropLists(row:number):void{
  const base=row*4,refs=Math.max(0,this.counts[base]!),named=this.counts[base+1]!+this.counts[base+2]!,sources=this.counts[base+3]!;let at=this.at[row]!;
  for(let index=0;index<refs;index++){const id=this.arena[at++]!;this.digests.reference(id,-1);this.digests.release(id);}
  for(let index=0;index<named;index++)this.digests.release(this.arena[at++]!);
  for(let index=0;index<sources;index++){this.paths.release(this.arena[at++]!);this.digests.release(this.arena[at++]!);}
  if(this.self[row]!==NONE)this.digests.release(this.self[row]!);
  if(this.toolchain[row]!==NONE)this.digests.release(this.toolchain[row]!);
  this.unchain(row);
  if(this.slot[row]!==NONE)this.digests.release(this.slot[row]!);
  this.holes+=at-this.at[row]!;this.counts[base]=NONE;this.counts[base+1]=0;this.counts[base+2]=0;this.counts[base+3]=0;this.at[row]=0;
  this.slot[row]=NONE;this.self[row]=NONE;this.toolchain[row]=NONE;this.kind[row]=0;
  if((this.flags[row]!&META)!==0)this.metas--;
  this.flags[row]=this.flags[row]!&ALIVE;this.stored[row]=Number.NaN;
 }

 /** 🌾️ How many values the index holds. */
 get size():number{return this.byKey.size;}
 /** 📐️ One more than the highest row ever used (the length a per-row array needs). */
 get extent():number{return this.top;}
 /** 🪴️ How many of them carry a sidecar. */
 get slotted():number{return this.metas;}
 /** 🪨️ The bytes of all values. */
 get bytes():number{return this.total;}
 /** 🧊️ The bytes the index occupies in memory: columns, arena, both tables and the keys. */
 get footprintBytes():number{return this.sizes.byteLength*4+this.slot.byteLength*7+this.counts.byteLength+this.keyspace.byteLength*4+this.arena.byteLength+this.digests.bytes+this.paths.bytes+this.keyCharacters*2+this.byKey.size*64+this.heads.size*48+this.causes.size*96;}
 /** 💧️ The row of a key, or `-1`. */
 row(key:string):number{return this.byKey.get(key)??NONE;}
 /** 🔑️ The keys of the values, live (a key added or removed meanwhile is or is not visited, as a `Map` iterates). */
 keys():IterableIterator<string>{return this.byKey.keys();}
 /** 🌊️ The key of a row. */
 key(row:number):string{return this.names[row]!;}
 /** ❤️ Whether a row holds a value now. */
 alive(row:number):boolean{return row>=0&&row<this.top&&(this.flags[row]!&ALIVE)!==0;}
 /** 🚶️ Visits every row that holds a value now, without a copy (the index must not change during the visit). */
 eachRow(visit:(row:number)=>void):void{for(const row of this.byKey.values())visit(row);}
 /** 🌀️ The rows that hold a value now, as a copy. */
 rows():Int32Array{const rows=new Int32Array(this.byKey.size);let at=0;for(const row of this.byKey.values())rows[at++]=row;return rows;}
 /** 🏷️ The keyspace of a row (`ac`, `cas`, `nx` or `other`). */
 keyspaceOf(row:number):typeof REMOTE_CACHE_INDEX_KEYSPACES_V1[number]{return REMOTE_CACHE_INDEX_KEYSPACES_V1[this.keyspace[row]!]!;}
 /** 🎈️ The namespace of a row. */
 namespaceOf(row:number):string{return this.spaceNames[this.space[row]!]!;}
 sizeOf(row:number):number{return this.sizes[row]!;}
 accessedOf(row:number):number{return this.used[row]!;}
 /** 🕰️ When the sidecar of a row stored or claimed it, `undefined` without a sidecar. */
 storedAtOf(row:number):number|undefined{const value=this.stored[row]!;return Number.isNaN(value)?undefined:value;}
 /** 🎯️ When this process last wrote the value of a row, `undefined` when it did not. */
 writtenAtOf(row:number):number|undefined{const value=this.written[row]!;return Number.isNaN(value)?undefined:value;}
 hasMeta(row:number):boolean{return (this.flags[row]!&META)!==0;}
 /** 🎲️ Whether the blobs a row references are known (from its sidecar or read once from its value). */
 refsKnown(row:number):boolean{return (this.flags[row]!&KNOWN)!==0;}
 /** 🪢️ The slot of a row, `undefined` without a sidecar. */
 slotOf(row:number):string|undefined{return this.slot[row]===NONE?undefined:this.digests.hex(this.slot[row]!);}
 /** 🧩️ The declared kind of a row, `undefined` when it declared nothing. */
 declaredKindOf(row:number):DeclarationV1["kind"]|undefined{const kind=this.kind[row]!;return kind===0?undefined:KINDS[kind-1];}
 /** 🪁️ The digest ids of the blobs a row references, a view of the arena (empty while unknown). */
 refIds(row:number):Int32Array{const start=this.at[row]!;return this.arena.subarray(start,start+Math.max(0,this.counts[row*4]!));}
 /** 🧵️ The digest ids of the files a declared row consumed. */
 externIds(row:number):Int32Array{const base=row*4,start=this.at[row]!+Math.max(0,this.counts[base]!);return this.arena.subarray(start,start+this.counts[base+1]!);}
 /** 🧶️ The digest ids of the entries a declared row named. */
 unitIds(row:number):Int32Array{const base=row*4,start=this.at[row]!+Math.max(0,this.counts[base]!)+this.counts[base+1]!;return this.arena.subarray(start,start+this.counts[base+2]!);}
 /** 🌿️ The declared sources of a row as pairs `path id, digest id`. */
 sourceIds(row:number):Int32Array{const base=row*4,start=this.at[row]!+Math.max(0,this.counts[base]!)+this.counts[base+1]!+this.counts[base+2]!;return this.arena.subarray(start,start+2*this.counts[base+3]!);}
 selfId(row:number):number{return this.self[row]!;}
 toolchainId(row:number):number{return this.toolchain[row]!;}
 /** 🪡️ The hex digests of the blobs a row references, `undefined` while unknown. */
 refsOf(row:number):readonly string[]|undefined{if(!this.refsKnown(row))return undefined;return Array.from(this.refIds(row),id=>this.digests.hex(id));}

 /** 👣️ Adds a value or updates its size and last use; answers its row. */
 upsert(key:string,size:number,accessed:number):number{
  const known=this.byKey.get(key);
  if(known!==undefined){this.total+=size-this.sizes[known]!;this.sizes[known]=size;this.used[known]=accessed;return known;}
  let row=this.free.pop();if(row===undefined){if(this.top===this.capacity)this.grow();row=this.top++;}
  const parts=key.split("/"),namespace=parts.length===4?parts[0]!:"",space=REMOTE_CACHE_INDEX_KEYSPACES_V1.indexOf(parts.length===4?parts[1] as "ac":"other");
  let id=this.spaces.get(namespace);if(id===undefined){if(this.spaceNames.length>=65536)throw refuseBuildV1("failed","remote-cache.at-most-65-536-namespaces-per-index");id=this.spaceNames.length;this.spaces.set(namespace,id);this.spaceNames.push(namespace);}
  this.byKey.set(key,row);this.names[row]=key;this.keyCharacters+=key.length;
  this.sizes[row]=size;this.used[row]=accessed;this.stored[row]=Number.NaN;this.written[row]=Number.NaN;this.space[row]=id;this.keyspace[row]=space<0?3:space;
  this.slot[row]=NONE;this.self[row]=NONE;this.toolchain[row]=NONE;this.kind[row]=0;this.verdicts[row]=0;this.flags[row]=ALIVE;this.at[row]=0;
  this.counts[row*4]=NONE;this.counts[row*4+1]=0;this.counts[row*4+2]=0;this.counts[row*4+3]=0;this.next[row]=NONE;this.previous[row]=NONE;
  this.causes.delete(row);this.total+=size;return row;
 }
 private retire(row:number):void{this.names[row]=undefined;this.causes.delete(row);this.verdicts[row]=0;this.free.push(row);}
 /** 🦉️ Marks a row used at `accessed`. */
 touch(row:number,accessed:number):void{this.used[row]=accessed;}
 /** 🐝️ Records that this process wrote the value of a row at `at`. */
 wrote(row:number,at:number):void{this.written[row]=at;}
 /** 🗑️ Removes the value of a key; answers its row or `-1`. */
 remove(key:string):number{
  const row=this.byKey.get(key);if(row===undefined)return NONE;
  this.dropLists(row);this.byKey.delete(key);this.keyCharacters-=key.length;this.total-=this.sizes[row]!;this.flags[row]=0;
  if(this.parking.paused)this.parking.park(row);else this.retire(row);
  return row;
 }
 /** 🦋️ Takes in the sidecar of a row: its slot, the time it was stored, its references and declaration (a declaration of another version than 2 counts as none); replaces what the row held. The new names are interned before the old ones are given back, so a digest or path the row keeps keeps its id even while a pass parks freed ids. */
 setMeta(row:number,meta:RemoteCacheIndexEntryV1):void{
  const declaration=meta.declaration?.version===2?meta.declaration:undefined,sources=declaration?.sources??[],externs=declaration?.externs??[],units=declaration?.units??[],refs=meta.refs;
  const intern=(hash:string):number=>this.digests.intern(hash),refIds=refs.map(intern);
  const listed=[...refIds,...externs.map(intern),...units.map(intern),...sources.flatMap(source=>[this.paths.intern(source.path),intern(source.sha256)])];
  const toolchain=declaration===undefined?NONE:intern(declaration.toolchain),self=declaration?.self===undefined?NONE:intern(declaration.self),slot=meta.slot===undefined?NONE:intern(meta.slot);
  this.dropLists(row);
  const start=this.reserve(listed.length);this.arena.set(listed,start);
  for(const id of refIds)this.digests.reference(id,1);
  const base=row*4;this.at[row]=start;this.counts[base]=refs.length;this.counts[base+1]=externs.length;this.counts[base+2]=units.length;this.counts[base+3]=sources.length;
  this.stored[row]=meta.storedAt;this.kind[row]=declaration===undefined?0:KINDS.indexOf(declaration.kind)+1;
  this.toolchain[row]=toolchain;this.self[row]=self;
  this.flags[row]=ALIVE|META|KNOWN|(declaration?.units===undefined?0:UNITS);this.metas++;
  if(slot!==NONE){this.slot[row]=slot;this.chain(row);}
 }
 /** 🐚️ Records the blobs a row without a sidecar references (read once from its value). */
 setRefs(row:number,refs:readonly string[]):void{
  if(this.hasMeta(row))return;
  const ids=refs.map(hash=>this.digests.intern(hash));
  this.dropLists(row);
  const start=this.reserve(ids.length);this.arena.set(ids,start);
  for(const id of ids)this.digests.reference(id,1);
  this.at[row]=start;this.counts[row*4]=refs.length;this.flags[row]=ALIVE|KNOWN;
 }
 /** 🪸️ Forgets the sidecar and the references of a row (its value stays). */
 clearMeta(row:number):void{this.dropLists(row);}
 /** 🧱️ The sidecar of a row as the document it was read from, `undefined` without one. */
 meta(row:number):RemoteCacheMetaV1|undefined{
  if(!this.hasMeta(row)||this.slot[row]===NONE)return undefined;
  const hex=(ids:Int32Array):string[]=>Array.from(ids,id=>this.digests.hex(id)),kind=this.declaredKindOf(row),sources=this.sourceIds(row),rows:{path:string;sha256:string}[]=[];
  for(let at=0;at<sources.length;at+=2)rows.push({path:this.paths.text(sources[at]!),sha256:this.digests.hex(sources[at+1]!)});
  return {version:1,slot:this.digests.hex(this.slot[row]!),storedAt:this.stored[row]!,refs:hex(this.refIds(row)),...kind===undefined?{}:{declaration:{version:2,kind,...this.self[row]===NONE?{}:{self:this.digests.hex(this.self[row]!)},toolchain:this.digests.hex(this.toolchain[row]!),sources:rows,externs:hex(this.externIds(row)),...(this.flags[row]!&UNITS)===0?{}:{units:hex(this.unitIds(row))}}}};
 }
 /** 🔭️ The keys stored under one slot of a namespace with the time each was stored, newest first, at most `limit`; equal times keep the order in which the entries took their sidecars (a stable sort). */
 keysOfSlot(namespace:string,slot:string,limit:number):Readonly<{key:string;storedAtMs:number}>[]{
  const best:{key:string;storedAtMs:number}[]=[],space=this.spaces.get(namespace),id=this.digests.find(slot);
  if(limit<=0||space===undefined||id===NONE)return best;
  for(let row=this.heads.get(id*65536+space)??NONE;row!==NONE;row=this.next[row]!){
   const storedAtMs=this.stored[row]!;if(best.length===limit&&storedAtMs<best[limit-1]!.storedAtMs)continue;
   let at=best.length;while(at>0&&best[at-1]!.storedAtMs<=storedAtMs)at--;
   const key=this.names[row]!;best.splice(at,0,{key:key.slice(key.lastIndexOf("/")+1),storedAtMs});if(best.length>limit)best.pop();
  }
  return best;
 }
 /** 🥀️ Records the staleness verdict of a row (`undefined` forgets it). */
 judge(row:number,verdict:StalenessVerdictV1|undefined):void{
  if(verdict===undefined){this.verdicts[row]=0;this.causes.delete(row);return;}
  const state=STATES[verdict.state];this.verdicts[row]=state;
  if(state===3)this.causes.set(row,verdict);else this.causes.delete(row);
 }
 /** 🪜️ The last staleness verdict of a row, `undefined` when none was recorded. */
 verdictOf(row:number):StalenessVerdictV1|undefined{const state=this.verdicts[row]!;return state===3?this.causes.get(row):VERDICTS[state] as StalenessVerdictV1|undefined;}
 /** 🛟️ How many rows carry a verdict. */
 get judged():number{let count=0;for(const row of this.byKey.values())if(this.verdicts[row]!==0)count++;return count;}
 /** ⚓️ Starts a pass that keeps row, digest or path ids across an `await`; answers the pass to end. */
 pause():RemoteCacheIndexPassV1{return Object.freeze({rows:this.parking.begin(),digests:this.digests.pause(),paths:this.paths.pause()});}
 /** 🪣️ Ends a pass; what was removed meanwhile is freed as soon as no open pass can hold it. */
 resume(pass:RemoteCacheIndexPassV1):void{this.digests.resume(pass.digests);this.paths.resume(pass.paths);this.parking.end(pass.rows);this.parking.drain(row=>this.retire(row));}
 /** 🧮️ How many removed rows wait for a pass to end before their row is reused. */
 get parked():number{return this.parking.size;}
 /** 🧺️ Gives the holes of the arena back (what `shed` asks under memory pressure). */
 shrink():void{if(!this.parking.paused&&this.holes>0)this.compact(0);}
}
