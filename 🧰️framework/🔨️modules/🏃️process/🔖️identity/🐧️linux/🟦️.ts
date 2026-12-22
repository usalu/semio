import {closeSync,constants,openSync,readSync} from "node:fs";
import {endianness} from "node:os";
import {processPidLivenessV1} from "../🫀️pid-existence/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

const limits=schema.definitions.LinuxObservation.const,maximumU64=18446744073709551615n,maximumExact=BigInt(Number.MAX_SAFE_INTEGER);

function bounded(path:string,maximum:number):Uint8Array {
 const fd=openSync(path,constants.O_RDONLY|(constants.O_NOFOLLOW??0)|(constants.O_NONBLOCK??0));
 try{
  const bytes=Buffer.allocUnsafe(maximum+1);
  let length=0;
  while(length<bytes.length){
   const count=readSync(fd,bytes,length,bytes.length-length,null);
   if(count===0)return bytes.subarray(0,length);
   length+=count;
  }
  throw Error("Kernel observation exceeds its size bound");
 }finally{closeSync(fd);}
}

/** 🧭️ Reads AT_CLKTCK from a complete Linux auxiliary vector in the process ABI.
 * @see https://man7.org/linux/man-pages/man3/getauxval.3.html */
export function linuxAuxiliaryClockTicksV1(bytes:Uint8Array,word:4|8,little:boolean):number|undefined{
 if((word!==4&&word!==8)||bytes.byteLength>limits.maximumAuxvBytes||bytes.byteLength===0||bytes.byteLength%(word*2)!==0)return;
 const view=new DataView(bytes.buffer,bytes.byteOffset,bytes.byteLength);
 const read=(offset:number)=>word===8?view.getBigUint64(offset,little):BigInt(view.getUint32(offset,little));
 let rate:number|undefined;
 for(let offset=0;offset<bytes.byteLength;offset+=word*2){
  const tag=read(offset),value=read(offset+word);
  if(tag===0n)return value===0n&&offset+word*2===bytes.byteLength?rate:undefined;
  if(tag===BigInt(limits.clockTicksTag)){
   if(rate!==undefined||value===0n||value>maximumExact)return;
   rate=Number(value);
  }
 }
}

let clockTicks:number|undefined;
function wordBytes(arch:string):4|8|undefined{
 switch(arch){
  case "arm":case "ia32":case "ppc":case "s390":return 4;
  case "arm64":case "loong64":case "ppc64":case "riscv64":case "s390x":case "x64":return 8;
 }
}

/** 🕰️ Observes the current Linux ABI clock rate without starting a command. */
export function readLinuxClockTicksV1():number|undefined{
 if(process.platform!=="linux")return;
 const word=wordBytes(process.arch);
 if(word===undefined)return;
 try{return clockTicks??=linuxAuxiliaryClockTicksV1(bounded("/proc/self/auxv",limits.maximumAuxvBytes),word,endianness()==="LE");}
 catch{return undefined;}
}

let bootSeconds:bigint|undefined;
function readBootSeconds():bigint|undefined{
 if(bootSeconds!==undefined)return bootSeconds;
 const fd=openSync("/proc/stat",constants.O_RDONLY|(constants.O_NOFOLLOW??0)|(constants.O_NONBLOCK??0));
 try{
  const chunk=Buffer.allocUnsafe(limits.bootChunkBytes);
  let remaining=limits.maximumBootBytes,carry="";
  while(remaining>0){
   const count=readSync(fd,chunk,0,Math.min(chunk.length,remaining),null);
   if(count===0)return;
   remaining-=count;
   const lines=chunk.toString("utf8",0,count).split("\n"),tail=lines.pop()!;
   if(lines.length===0){carry=carry.length+tail.length<=limits.maximumBootLineBytes?carry+tail:"!";continue;}
   lines[0]=carry+lines[0];
   for(const line of lines){
    const stamp=/^btime ([1-9]\d*)$/u.exec(line);
    if(stamp!==null){
     if(stamp[1]!.length>20)return;
     const seconds=BigInt(stamp[1]!);
     return seconds*1000n<=maximumExact?bootSeconds=seconds:undefined;
    }
   }
   carry=tail.length<=limits.maximumBootLineBytes?tail:"!";
  }
 }finally{closeSync(fd);}
}

/** 🪪️ A Linux process birth on the host boot clock, with exiting distinguished from disappearance.
 * @see https://man7.org/linux/man-pages/man5/proc_pid_stat.5.html */
export type LinuxProcessOwnerV1=Readonly<{pid:number;startMs:number;bootAtMs:number;nowMs:number;exiting:boolean}>;
export type LinuxProcessOwnerPortsV1=Readonly<{
 stat:(pid:number)=>string;
 bootSeconds:()=>bigint|undefined;
 clockTicks:()=>number|undefined;
 liveness:typeof processPidLivenessV1;
 now:()=>number;
}>;

const system:LinuxProcessOwnerPortsV1={
 stat:pid=>Buffer.from(bounded("/proc/"+pid+"/stat",limits.maximumPidStatBytes)).toString("utf8"),
 bootSeconds:readBootSeconds,clockTicks:readLinuxClockTicksV1,liveness:processPidLivenessV1,now:Date.now,
};

/** 📖️ Reads a bounded Linux process-start observation without degrading its precision or assuming a missing PID. */
export function readLinuxProcessOwnerV1(pid:number,ports=system):LinuxProcessOwnerV1|"gone"|"unknown"{
 if(!Number.isSafeInteger(pid)||pid<1||pid>limits.maximumProcessId||ports===system&&process.platform!=="linux")return "unknown";
 try{
  const stat=ports.stat(pid),open=stat.indexOf("("),close=stat.lastIndexOf(")");
  if(open<1||close<=open||stat.slice(0,open).trim()!==String(pid)||Buffer.byteLength(stat)>limits.maximumPidStatBytes)return "unknown";
  const fields=stat.slice(close+1).trim().split(/\s+/u),state=fields[0],tick=fields[19];
  if(state===undefined||!/^[A-Za-z]$/u.test(state)||tick===undefined||!/^\d{1,20}$/u.test(tick))return "unknown";
  const boot=ports.bootSeconds(),rate=ports.clockTicks(),now=ports.now();
  if(boot===undefined||boot<=0n||rate===undefined||!Number.isSafeInteger(rate)||rate<=0||!Number.isSafeInteger(now))return "unknown";
  const bootAtMs=boot*1000n,elapsed=BigInt(tick)*1000n;
  if(elapsed>maximumU64)return "unknown";
  const startMs=bootAtMs+elapsed/BigInt(rate);
  if(startMs>BigInt(now))return "unknown";
  return {pid,startMs:Number(startMs),bootAtMs:Number(bootAtMs),nowMs:now,exiting:state==="Z"||state==="X"||state==="x"};
 }catch(error){
  const code=(error as NodeJS.ErrnoException)?.code;
  return (code==="ENOENT"||code==="ESRCH")&&ports.liveness(pid)==="absent"?"gone":"unknown";
 }
}
