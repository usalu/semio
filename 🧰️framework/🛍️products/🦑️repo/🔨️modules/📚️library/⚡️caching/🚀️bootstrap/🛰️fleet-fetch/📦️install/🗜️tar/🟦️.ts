import {open,lstat} from "node:fs/promises";
import {join} from "node:path";
import {createGzip} from "node:zlib";
import {Transform} from "node:stream";
import {FLEET_FETCH_POLICY_V1 as policy} from "../../🟦️.ts";
import { refuseCachingV1 } from "../../../../📖️texts/🟦️.ts";

const BLOCK=512,OCTAL_SIZE=8**11,ascii=/^[\x20-\x7e]*$/u;
const split=(name:string):Readonly<{name:string;prefix:string}>|undefined=>{
 if(!ascii.test(name))return undefined;
 if(name.length<=100)return {name,prefix:""};
 for(let at=name.indexOf("/");at>0&&at<=155;at=name.indexOf("/",at+1))if(name.length-at-1<=100&&at<name.length-1)return {name:name.slice(at+1),prefix:name.slice(0,at)};
 return undefined;
};
const header=(name:string,prefix:string,mode:number,size:number,type:"0"|"5"|"x"):Buffer=>{
 const block=Buffer.alloc(BLOCK),octal=(value:number,at:number,width:number):void=>{block.write(value.toString(8).padStart(width-1,"0"),at,"ascii");};
 block.write(name,0,100,"ascii");octal(mode,100,8);octal(0,108,8);octal(0,116,8);octal(size<OCTAL_SIZE?size:0,124,12);octal(policy.installEntryModifiedSeconds,136,12);
 block.fill(0x20,148,156);block.write(type,156,"ascii");block.write("ustar\u000000",257,"ascii");block.write(prefix,345,155,"ascii");
 block.write(block.reduce((sum,byte)=>sum+byte,0).toString(8).padStart(6,"0")+"\0 ",148,"ascii");
 return block;
};
const padding=(size:number):Buffer=>Buffer.alloc((BLOCK-size%BLOCK)%BLOCK);
const record=(key:string,value:string):string=>{
 const body=` ${key}=${value}\n`,bytes=Buffer.byteLength(body);
 let length=bytes+String(bytes).length;
 length=bytes+String(length).length;
 return length+body;
};
/** 🏷️ The header blocks of one entry: a ustar header, preceded by a pax record when the name or the size does not fit it. @see https://pubs.opengroup.org/onlinepubs/9699919799/utilities/pax.html */
const headers=(name:string,mode:number,size:number,type:"0"|"5"):Buffer[]=>{
 const fits=split(name);
 if(fits&&size<OCTAL_SIZE)return [header(fits.name,fits.prefix,mode,size,type)];
 const short=name.replace(/[^\x20-\x7e]/gu,"_").slice(-100),body=Buffer.from((fits?"":record("path",name))+(size<OCTAL_SIZE?"":record("size",String(size))));
 return [header("PaxHeader",""  ,0o644,body.byteLength,"x"),body,padding(body.byteLength),header(short,"",mode,size,type)];
};

async function* archive(root:string,entries:readonly string[],check:()=>void):AsyncGenerator<Buffer>{
 const refused=()=>refuseCachingV1("failed","bootstrap.tar-refused-a-unit-of-the-install");
 for(const entry of entries){
  check();
  const path=join(root,...entry.split("/")),facts=await lstat(path);
  if(facts.isDirectory()){yield* headers(entry+"/",0o755,0,"5");continue;}
  if(!facts.isFile())throw refused();
  yield* headers(entry,facts.mode&0o111?0o755:0o644,facts.size,"0");
  const file=await open(path,"r");
  try{
   let read=0;
   for(;;){
    check();
    const chunk=Buffer.allocUnsafe(Math.min(policy.installTarBlockBytes,facts.size-read+1)),{bytesRead}=await file.read(chunk,0,chunk.length,read);
    if(bytesRead===0)break;
    read+=bytesRead;
    if(read>facts.size)throw refused();
    yield chunk.subarray(0,bytesRead);
   }
   if(read!==facts.size)throw refused();
  }finally{await file.close();}
  yield padding(facts.size);
 }
 yield Buffer.alloc(BLOCK*2);
}

async function* blocks(source:AsyncIterable<Buffer>):AsyncGenerator<Buffer>{
 let held=Buffer.allocUnsafe(policy.installTarBlockBytes),used=0;
 for await(const chunk of source)for(let at=0;at<chunk.length;){
  const taken=chunk.copy(held,used,at);at+=taken;used+=taken;
  if(used===held.length){yield held;held=Buffer.allocUnsafe(policy.installTarBlockBytes);used=0;}
 }
 if(used>0)yield held.subarray(0,used);
}

/** 🗜️ The archive of one unit and its compressor, such that the bytes depend only on the relative paths, the file contents and whether a file is executable: entries in the given order, one fixed modification time, modes 755 or 644, owner and group 0 without names, fixed input blocks, level 1, and the operating system byte of the gzip header set to unknown (the header holds no time). It reads the tree and never changes it.
 * @see https://www.rfc-editor.org/rfc/rfc1952 */
export function fleetInstallUnitArchiveV1(root:string,entries:readonly string[],check:()=>void):readonly [AsyncIterable<Buffer>,ReturnType<typeof createGzip>,Transform]{
 let at=0;
 const unnamed=new Transform({transform(chunk:Buffer,_encoding,done){if(at<=9&&9<at+chunk.length)chunk[9-at]=255;at+=chunk.length;done(null,chunk);}});
 return [blocks(archive(root,entries,check)),createGzip({level:1}),unnamed];
}
