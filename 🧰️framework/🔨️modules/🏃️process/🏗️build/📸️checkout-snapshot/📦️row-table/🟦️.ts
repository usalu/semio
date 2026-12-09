import type {CheckoutRowV1} from "../🟦️.ts";
import { refuseProcessV1 } from "../../../📖️texts/🟦️.ts";

const utf8UnitV1=(unit:number):number=>unit>=0xd800&&unit<=0xdfff?unit+0x2000:unit>=0xe000?unit-0x800:unit;

/** 🔤️ Orders two paths by their UTF-8 bytes without encoding either: UTF-8 order is code point order, and UTF-16 units agree with it once the surrogates are moved above the other BMP units. */
export function compareUtf8PathsV1(left:string,right:string):number{
 const shared=Math.min(left.length,right.length);
 for(let index=0;index<shared;index++){
  const a=left.charCodeAt(index),b=right.charCodeAt(index);
  if(a!==b)return utf8UnitV1(a)-utf8UnitV1(b);
 }
 return left.length-right.length;
}

const hexPattern=/^[a-f0-9]{64}$/u;

/** 🗃️ The rows of one checkout as a path table plus typed columns (kind and mode flags, byte counts, the 32 raw digest bytes of every file), so a 176 000 row snapshot costs a few megabytes instead of a million row objects. Row objects exist only while a caller asks for them with `rows()`.
 * @see ../🟦️.ts */
export class CheckoutRowTableV1{
 private paths:string[]=[];
 private flags=new Uint8Array(1024);
 private sizes=new Float64Array(1024);
 private digests=new Uint8Array(1024*32);
 private targets=new Map<number,string>();
 /** 🔢️ How many rows the table holds. */
 get length():number{return this.paths.length;}

 /** ➕️ Appends one file row. */
 addFile(path:string,sha256:string,bytes:number,executable:boolean):number{
  if(!hexPattern.test(sha256))throw refuseProcessV1("invalid","build.a-sha-256-digest-of-64-lowercase");
  const index=this.reserve(path);
  this.flags[index]=executable?2:0;
  this.sizes[index]=bytes;
  this.digests.set(Buffer.from(sha256,"hex"),index*32);
  return index;
 }

 /** ➕️ Appends one symbolic link row. */
 addLink(path:string,target:string):number{
  const index=this.reserve(path);
  this.flags[index]=1;
  this.targets.set(index,target);
  return index;
 }

 /** ✏️ Replaces the digest and size of one file row. */
 setFile(index:number,sha256:string,bytes:number):void{
  if(this.flags[index]===1||!hexPattern.test(sha256))throw refuseProcessV1("invalid","build.a-file-row-and-a-sha-256");
  this.sizes[index]=bytes;
  this.digests.set(Buffer.from(sha256,"hex"),index*32);
 }

 pathAt(index:number):string{return this.paths[index]!;}
 isFile(index:number):boolean{return this.flags[index]!==1;}
 isExecutable(index:number):boolean{return this.flags[index]===2;}
 bytesAt(index:number):number{return this.sizes[index]!;}
 sha256At(index:number):string{return Buffer.from(this.digests.buffer,this.digests.byteOffset+index*32,32).toString("hex");}

 /** 📊️ The number of file rows, their total bytes. */
 totals():Readonly<{files:number;bytes:number}>{
  let files=0,bytes=0;
  for(let index=0;index<this.length;index++)if(this.flags[index]!==1){files++;bytes+=this.sizes[index]!;}
  return {files,bytes};
 }

 /** 🔀️ Puts the rows into canonical UTF-8 path order. */
 sort():this{
  const order=Uint32Array.from({length:this.length},(_,index)=>index).sort((left,right)=>compareUtf8PathsV1(this.paths[left]!,this.paths[right]!));
  const paths:string[]=new Array(order.length),flags=new Uint8Array(this.flags.length),sizes=new Float64Array(this.sizes.length),digests=new Uint8Array(this.digests.length),targets=new Map<number,string>();
  order.forEach((from,to)=>{
   paths[to]=this.paths[from]!;flags[to]=this.flags[from]!;sizes[to]=this.sizes[from]!;
   digests.set(this.digests.subarray(from*32,from*32+32),to*32);
   const target=this.targets.get(from);
   if(target!==undefined)targets.set(to,target);
  });
  this.paths=paths;this.flags=flags;this.sizes=sizes;this.digests=digests;this.targets=targets;
  return this;
 }

 /** 🧾️ The canonical rows text of the table in its current order; sorted tables give the sealed digest's input. */
 text():string{return Array.from(this.textChunks()).join("");}

 /** 🧵️ Emits the canonical text in row batches without retaining the complete ledger. */
 *textChunks():IterableIterator<string>{
  for(let start=0;start<this.length;start+=4096){
   let chunk="";
   for(let index=start;index<Math.min(this.length,start+4096);index++){
    const path=this.paths[index]!;
    if(/[\t\n]/u.test(path))throw refuseProcessV1("invalid","build.snapshot-paths-must-not-contain-tabs-or",{detail:JSON.stringify(path)});
    chunk+=this.flags[index]===1?"l\t"+path+"\t"+this.targets.get(index)+"\n":"f\t"+path+"\t"+this.sha256At(index)+"\t"+(this.flags[index]===2?"x":"-")+"\n";
   }
   yield chunk;
  }
 }

 /** 🧱️ Materializes the row objects, for callers that really need them. */
 rows():readonly CheckoutRowV1[]{
  return Object.freeze(Array.from({length:this.length},(_,index):CheckoutRowV1=>this.flags[index]===1
   ?{kind:"link",path:this.paths[index]!,target:this.targets.get(index)!}
   :{kind:"file",path:this.paths[index]!,sha256:this.sha256At(index),bytes:this.sizes[index]!,executable:this.flags[index]===2}));
 }

 /** 🏗️ Builds a table from row objects. */
 static from(rows:readonly CheckoutRowV1[]):CheckoutRowTableV1{
  const table=new CheckoutRowTableV1();
  for(const row of rows)row.kind==="file"?table.addFile(row.path,row.sha256,row.bytes,row.executable):table.addLink(row.path,row.target);
  return table;
 }

 private reserve(path:string):number{
  const index=this.paths.length;
  this.paths.push(path);
  if(index>=this.flags.length){
   const capacity=this.flags.length*2,flags=new Uint8Array(capacity),sizes=new Float64Array(capacity),digests=new Uint8Array(capacity*32);
   flags.set(this.flags);sizes.set(this.sizes);digests.set(this.digests);
   this.flags=flags;this.sizes=sizes;this.digests=digests;
  }
  return index;
 }
}
