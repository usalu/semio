import{createRequire}from"node:module";
import{windowsFileTimeUnixMillisecondsV1}from"../../../🪪️agent-sessions/🧭️ancestry/🪟️native/🟦️.ts";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};

/** 📐️ The byte layouts of the kernel32 structures and the access rights the native Windows memory reader uses.
 * @see ./🧬️schema/🔣️.json */
export const WINDOWS_MEMORY_LAYOUT_V1=schema.definitions.Layout.const;
const L=WINDOWS_MEMORY_LAYOUT_V1;

/** 🤷️ Why Windows memory is unknown: this is no Windows host (`platform`) or a kernel32 call failed (`host-call`, named with its error code); an unknown never raises the pressure of a host.
 * @see ./🧬️schema/🔣️.json */
export type WindowsMemoryUnknownV1=Readonly<{known:false;reason:"platform"|"host-call";call:string;error:number;detail:string;text:Readonly<{en:string;de:string}>}>;

/** 🌡️ The machine facts of `GlobalMemoryStatusEx`: physical and commit (page file) totals and what is still available.
 * @see https://learn.microsoft.com/en-us/windows/win32/api/sysinfoapi/ns-sysinfoapi-memorystatusex */
export type WindowsMemoryFactsV1=Readonly<{known:true;totalBytes:number;availableBytes:number;commitLimitBytes:number;commitAvailableBytes:number;loadPercent:number}>|WindowsMemoryUnknownV1;

/** 🧾️ One process of the toolhelp snapshot with its command line and the memory of its kernel counters (`null` when the process cannot be opened). */
export type WindowsProcessRowV1=Readonly<{pid:number;parent:number;name:string;commandLine:string|null;workingSetBytes:number|null;privateBytes:number|null;birthEpochMs:number|null}>;

/** 🗂️ The process table of the machine; `unreadable` counts the processes whose memory the kernel refused.
 * @see https://learn.microsoft.com/en-us/windows/win32/api/tlhelp32/nf-tlhelp32-createtoolhelp32snapshot */
export type WindowsProcessTableV1=Readonly<{known:true;unreadable:number;rows:readonly WindowsProcessRowV1[]}>|WindowsMemoryUnknownV1;

/** 🔌️ The typed port to the native Windows memory facts, injectable in tests. */
export type WindowsMemoryPortV1=Readonly<{memory:()=>WindowsMemoryFactsV1;processes:()=>WindowsProcessTableV1}>;

/** 🛑️ Builds the typed unknown of a Windows answer, in every language. */
export const windowsMemoryUnknownV1=(reason:"platform"|"host-call",call:string,error:number,detail:string=""):WindowsMemoryUnknownV1=>Object.freeze({known:false,reason,call,error,detail,text:Object.freeze(reason==="platform"?{en:"native Windows memory is read on Windows hosts only",de:"der native Windows-Speicher wird nur auf Windows-Rechnern gelesen"}:{en:`the Windows call ${call} failed (error ${error})${detail===""?"":": "+detail}`,de:`der Windows-Aufruf ${call} schlug fehl (Fehler ${error})${detail===""?"":": "+detail}`})});

type Kernel = Readonly<{
 GlobalMemoryStatusEx(buffer: Buffer): number;
 CreateToolhelp32Snapshot(flags: number, pid: number): bigint;
 Process32FirstW(snapshot: bigint, entry: Buffer): number;
 Process32NextW(snapshot: bigint, entry: Buffer): number;
 OpenProcess(access: number, inherit: number, pid: number): bigint;
 K32GetProcessMemoryInfo(handle: bigint, counters: Buffer, size: number): number;
 GetSystemTimePreciseAsFileTime(time: Buffer): void;
 GetProcessTimes(handle: bigint, birth: Buffer, exit: Buffer, kernel: Buffer, user: Buffer): number;
 CloseHandle(handle: bigint): number;
 GetLastError(): number;
 NtQueryInformationProcess(handle: bigint, informationClass: number, buffer: Buffer, length: number, returned: null): number;
 address(buffer: Buffer): bigint;
}>;
type MemoryKernel = Pick<Kernel, "GlobalMemoryStatusEx" | "GetLastError">;
type ProcessCountersKernel = Pick<Kernel, "OpenProcess" | "K32GetProcessMemoryInfo" | "CloseHandle">;
type CommandLineKernel = Pick<Kernel, "NtQueryInformationProcess" | "address">;
type ProcessTableKernel = Omit<Kernel, "GlobalMemoryStatusEx">;

const loadKernel=():Kernel=>{
 const{dlopen,ptr,FFIType:T}=createRequire(import.meta.url)("bun:ffi") as typeof import("bun:ffi");
 const ntdll=dlopen("ntdll.dll",{NtQueryInformationProcess:{args:[T.u64,T.u32,T.ptr,T.u32,T.ptr],returns:T.i32}}).symbols as unknown as Pick<Kernel,"NtQueryInformationProcess">;
 return{...ntdll,address:(buffer:Buffer)=>BigInt(ptr(buffer)),...dlopen("kernel32.dll",{
  GlobalMemoryStatusEx:{args:[T.ptr],returns:T.i32},
  CreateToolhelp32Snapshot:{args:[T.u32,T.u32],returns:T.u64},
  Process32FirstW:{args:[T.u64,T.ptr],returns:T.i32},
  Process32NextW:{args:[T.u64,T.ptr],returns:T.i32},
  OpenProcess:{args:[T.u32,T.i32,T.u32],returns:T.u64},
  K32GetProcessMemoryInfo:{args:[T.u64,T.ptr,T.u32],returns:T.i32},
  GetSystemTimePreciseAsFileTime:{args:[T.ptr],returns:T.void},
  GetProcessTimes:{args:[T.u64,T.ptr,T.ptr,T.ptr,T.ptr],returns:T.i32},
  CloseHandle:{args:[T.u64],returns:T.i32},
  GetLastError:{args:[],returns:T.u32}
 }).symbols as unknown as Omit<Kernel,"NtQueryInformationProcess"|"address">};
};

const fail=(kernel:Pick<Kernel,"GetLastError">,call:string):WindowsMemoryUnknownV1=>windowsMemoryUnknownV1("host-call",call,kernel.GetLastError());

/** 🪟️ Reads the machine facts through `GlobalMemoryStatusEx` of an already loaded kernel32. */
export function readWindowsMemoryV1(kernel:MemoryKernel):WindowsMemoryFactsV1{
 const buffer=Buffer.alloc(L.memoryStatus.size),view=new DataView(buffer.buffer,buffer.byteOffset,buffer.byteLength);view.setUint32(0,L.memoryStatus.size,true);
 if(!kernel.GlobalMemoryStatusEx(buffer))return fail(kernel,"GlobalMemoryStatusEx");
 const big=(offset:number):number=>Number(view.getBigUint64(offset,true));
 return Object.freeze({known:true,totalBytes:big(L.memoryStatus.totalPhysical),availableBytes:big(L.memoryStatus.availablePhysical),commitLimitBytes:big(L.memoryStatus.totalPageFile),commitAvailableBytes:big(L.memoryStatus.availablePageFile),loadPercent:Math.min(100,view.getUint32(L.memoryStatus.load,true))});
}

/** 🧵️ Reads the command line of an open process through `NtQueryInformationProcess(ProcessCommandLineInformation)` into the caller's reusable `buffer`: the answer is a UNICODE_STRING whose characters follow it inside the buffer; null when the kernel refuses or the answer points outside the buffer.
 * @see https://learn.microsoft.com/en-us/windows/win32/procthread/zwqueryinformationprocess */
export function readWindowsCommandLineV1(kernel:CommandLineKernel,handle:bigint,buffer:Buffer):string|null{
 const C=L.commandLine;
 if(kernel.NtQueryInformationProcess(handle,C.informationClass,buffer,buffer.length,null)!==0)return null;
 const length=buffer.readUInt16LE(C.length),offset=Number(buffer.readBigUInt64LE(C.buffer)-kernel.address(buffer));
 if(length===0)return"";
 return offset<C.unicodeStringSize||offset+length>buffer.length?null:buffer.toString("utf16le",offset,offset+length);
}

function readWindowsProcessCountersV1(kernel:ProcessCountersKernel,pid:number,details?:Readonly<{kernel:CommandLineKernel;buffer:Buffer;birth:(handle:bigint)=>number|null}>):Readonly<{workingSetBytes:number;privateBytes:number;commandLine:string|null;birthEpochMs:number|null}>|undefined{
 if(!Number.isInteger(pid)||pid<1||pid>0xffffffff)return undefined;
 const handle=kernel.OpenProcess(L.queryLimitedInformation,0,pid);
 if(handle===0n)return undefined;
 try{
  const counters=Buffer.alloc(L.memoryCounters.size),view=new DataView(counters.buffer,counters.byteOffset,counters.byteLength);
  view.setUint32(0,L.memoryCounters.size,true);
  if(!kernel.K32GetProcessMemoryInfo(handle,counters,L.memoryCounters.size))return undefined;
  const commandLine=details===undefined?null:readWindowsCommandLineV1(details.kernel,handle,details.buffer);
  return{workingSetBytes:Number(view.getBigUint64(L.memoryCounters.workingSet,true)),privateBytes:Number(view.getBigUint64(L.memoryCounters.privateUsage,true)),commandLine,birthEpochMs:details?.birth(handle)??null};
 }finally{kernel.CloseHandle(handle);}
}

/** 🎯️ Opens one exact Windows process, reads its working set and closes its handle without walking the process table. */
export function readWindowsProcessWorkingSetV1(kernel:ProcessCountersKernel,pid:number):number|undefined{
 const bytes=readWindowsProcessCountersV1(kernel,pid)?.workingSetBytes;
 return Number.isSafeInteger(bytes)?bytes:undefined;
}

let workingSetKernel:Kernel|null|undefined;
/** 🪟️ Supplies a single-process working-set measurement through the native Windows capacity backend. */
export function systemWindowsProcessWorkingSetV1(pid:number):number|undefined{
 if(process.platform!=="win32")return undefined;
 if(workingSetKernel===undefined){try{workingSetKernel=loadKernel();}catch{workingSetKernel=null;}}
 if(workingSetKernel===null)return undefined;
 try{return readWindowsProcessWorkingSetV1(workingSetKernel,pid);}catch{return undefined;}
}

/** 🗂️ Walks the toolhelp snapshot of an already loaded kernel32 and reads the memory counters and the command line of every process it may open (one reusable command-line buffer per walk). */
export function readWindowsProcessesV1(kernel:ProcessTableKernel):WindowsProcessTableV1{
 const clock=Buffer.alloc(L.fileTimeBytes);
 try{kernel.GetSystemTimePreciseAsFileTime(clock);}catch{clock.fill(0);}
 const observedTime=clock.readBigUInt64LE(0),snapshotTime=windowsFileTimeUnixMillisecondsV1(observedTime)===undefined?0n:observedTime;
 const invalid=BigInt(L.invalidHandle),snapshot=kernel.CreateToolhelp32Snapshot(L.snapshotProcesses,0);
 if(snapshot===invalid||snapshot===0n)return fail(kernel,"CreateToolhelp32Snapshot");
 const birth=Buffer.alloc(L.fileTimeBytes),exit=Buffer.alloc(L.fileTimeBytes),kernelTime=Buffer.alloc(L.fileTimeBytes),user=Buffer.alloc(L.fileTimeBytes);
 const details={kernel,buffer:Buffer.alloc(L.commandLine.bufferBytes),birth:(handle:bigint)=>{
  if(snapshotTime===0n)return null;
  birth.fill(0);exit.fill(0);
  try{if(!kernel.GetProcessTimes(handle,birth,exit,kernelTime,user)||exit.readBigUInt64LE(0)!==0n)return null;}
  catch{return null;}
  const ticks=birth.readBigUInt64LE(0);
  return ticks<snapshotTime?windowsFileTimeUnixMillisecondsV1(ticks)??null:null;
 }};
 const entry=Buffer.alloc(L.processEntry.size),view=new DataView(entry.buffer,entry.byteOffset,entry.byteLength),rows:WindowsProcessRowV1[]=[];let unreadable=0;
 try{
  view.setUint32(0,L.processEntry.size,true);
  let more=kernel.Process32FirstW(snapshot,entry);
  if(!more){const error=kernel.GetLastError();if(error!==18)return windowsMemoryUnknownV1("host-call","Process32FirstW",error);}
  while(more){
   const pid=view.getUint32(L.processEntry.processId,true),parent=view.getUint32(L.processEntry.parentProcessId,true);
   let name="";for(let index=0;index<L.processEntry.executableNameCharacters;index++){const unit=view.getUint16(L.processEntry.executableName+index*2,true);if(unit===0)break;name+=String.fromCharCode(unit);}
   const counters=readWindowsProcessCountersV1(kernel,pid,details);
   if(counters===undefined)unreadable++;
   rows.push(Object.freeze({pid,parent,name,commandLine:counters?.commandLine??null,workingSetBytes:counters?.workingSetBytes??null,privateBytes:counters?.privateBytes??null,birthEpochMs:counters?.birthEpochMs??null}));
   view.setUint32(0,L.processEntry.size,true);more=kernel.Process32NextW(snapshot,entry);
  }
 }finally{kernel.CloseHandle(snapshot);}
 return Object.freeze({known:true,unreadable,rows:Object.freeze(rows)});
}

/** 🏁️ Makes the port of the running machine: on Windows it calls kernel32 through `bun:ffi` (loaded on first use), anywhere else it answers the typed unknown `platform` without loading any foreign library; a failing load answers `host-call`.
 * @see ./🧪️tests/🟦️.ts */
export function systemWindowsMemoryPortV1(platform:NodeJS.Platform=process.platform):WindowsMemoryPortV1{
 if(platform!=="win32"){const unknown=windowsMemoryUnknownV1("platform","",0);return Object.freeze({memory:()=>unknown,processes:()=>unknown});}
 let kernel:Kernel|WindowsMemoryUnknownV1|undefined;
 const load=():Kernel|WindowsMemoryUnknownV1=>kernel??=((): Kernel|WindowsMemoryUnknownV1=>{try{return loadKernel();}catch(error){return windowsMemoryUnknownV1("host-call","dlopen kernel32.dll",0,String((error as Error)?.message??error).split("\n")[0]!);}})();
 const use=<T>(run:(kernel:Kernel)=>T):T|WindowsMemoryUnknownV1=>{const loaded=load();return"known"in loaded?loaded:run(loaded);};
 return Object.freeze({memory:()=>use(readWindowsMemoryV1),processes:()=>use(readWindowsProcessesV1)});
}
