import {randomBytes} from "node:crypto";
import {closeSync,constants,fstatSync,lstatSync,openSync,readSync,renameSync,rmSync,writeFileSync,type BigIntStats} from "node:fs";

const same=(left:BigIntStats,right:BigIntStats):boolean=>right.isFile()&&right.nlink===1n
 &&left.dev===right.dev&&left.ino===right.ino&&left.size===right.size&&left.mtimeNs===right.mtimeNs&&left.ctimeNs===right.ctimeNs;
const readable=(row:BigIntStats):boolean=>row.isFile()&&row.nlink===1n&&row.size<=BigInt(Number.MAX_SAFE_INTEGER);
const physical=(constants.O_NOFOLLOW??0)|(constants.O_NONBLOCK??0);
const validMaximum=(maximum:number):boolean=>Number.isSafeInteger(maximum)&&maximum>0;

function readTail(fd:number,size:number,maximum:number):Buffer|undefined{
 const start=Math.max(0,size-maximum),readAt=Math.max(0,start-1),bytes=Buffer.alloc(size-readAt);
 let read=0;
 while(read<bytes.length){
  const count=readSync(fd,bytes,read,bytes.length-read,readAt+read);
  if(count===0)return undefined;
  read+=count;
 }
 const first=start===0?0:bytes.indexOf(10)+1,last=bytes.lastIndexOf(10)+1;
 return bytes.subarray(first,last);
}

/** 📓️ Reads only complete alarm records within the physical journal's bounded byte suffix. */
export function readWardenAlarmTailV1(path:string,maximum:number):Buffer|undefined{
 if(!validMaximum(maximum))return undefined;
 let fd:number|undefined;
 try{
  const before=lstatSync(path,{bigint:true});
  if(!readable(before))return undefined;
  fd=openSync(path,constants.O_RDONLY|physical);
  if(!same(before,fstatSync(fd,{bigint:true})))return undefined;
  const tail=readTail(fd,Number(before.size),maximum);
  if(!same(before,fstatSync(fd,{bigint:true}))||!same(before,lstatSync(path,{bigint:true})))return undefined;
  return tail;
 }catch{return undefined;}finally{if(fd!==undefined)try{closeSync(fd);}catch{}}
}

/** 🖊️ Appends one Warden journal line and atomically trims a stable oversized suffix. */
export function appendWardenJournalLineV1(path:string,record:string,maximum:number,retain=Math.floor(maximum/2)):boolean{
 const extent=Buffer.byteLength(record);
 if(!validMaximum(maximum)||!Number.isSafeInteger(retain)||retain<0||retain>maximum||extent<2||extent>maximum||record.indexOf("\n")!==record.length-1)return false;
 let fd:number|undefined;
 try{
  const before=lstatSync(path,{bigint:true,throwIfNoEntry:false});
  if(before!==undefined&&!readable(before))return false;
  fd=openSync(path,physical|constants.O_RDWR|constants.O_APPEND|(before===undefined?constants.O_CREAT|constants.O_EXCL:0),0o600);
  const opened=fstatSync(fd,{bigint:true});
  if(!readable(opened)||!same(opened,lstatSync(path,{bigint:true}))||before!==undefined&&!same(before,opened))return false;
  let separator="";
  if(opened.size>0n){
   const last=Buffer.alloc(1);
   if(readSync(fd,last,0,1,Number(opened.size)-1)!==1)return false;
   if(last[0]!==10)separator="\n";
  }
  writeFileSync(fd,separator+record);
  const written=fstatSync(fd,{bigint:true});
  if(!same(written,lstatSync(path,{bigint:true})))return false;
  if(written.size<=BigInt(maximum))return true;
  const tail=readTail(fd,Number(written.size),Math.max(extent,retain));
  if(tail===undefined||!same(written,fstatSync(fd,{bigint:true})))return false;
  const temporary=path+"."+process.pid+"."+randomBytes(8).toString("hex")+".tmp";
  const staged=openSync(temporary,"wx",0o600);
  try{
   try{writeFileSync(staged,tail);}finally{closeSync(staged);}
   if(!same(written,lstatSync(path,{bigint:true})))return false;
   renameSync(temporary,path);
   return true;
  }finally{try{rmSync(temporary,{force:true});}catch{}}
 }catch{return false;}finally{if(fd!==undefined)try{closeSync(fd);}catch{}}
}
