/** 🧪️ Contract: native Windows memory is read through a typed port; any other platform answers the typed unknown without loading FFI, every answer is shaped by the schema, and the structure layouts match the kernel32 headers. Oracle: Ajv, an independent validator, and a hand-built MEMORYSTATUSEX decoded through a fake kernel. */
import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{join}from"node:path";
import Ajv from"ajv";
import{WINDOWS_MEMORY_LAYOUT_V1 as L,readWindowsCommandLineV1,readWindowsMemoryV1,readWindowsProcessesV1,systemWindowsMemoryPortV1,windowsMemoryUnknownV1}from"../🟦️.ts";
import schema from"../🧬️schema/🔣️.json";
import births from"./🧫️fixtures/birth.json";

const ajv=new Ajv({strict:true,allowUnionTypes:true});ajv.addSchema({...schema,$id:"native"});
const check=(name:string,value:unknown):boolean=>ajv.validate({$ref:"native#/definitions/"+name},value) as boolean;

test("a host that is not Windows answers the typed unknown in both languages and the schema agrees",()=>{
 for(const platform of["darwin","linux","freebsd"] as const){
  const port=systemWindowsMemoryPortV1(platform),memory=port.memory(),table=port.processes();
  expect<unknown>(memory).toEqual(table);expect(memory.known).toBe(false);
  if(!memory.known){expect(memory.reason).toBe("platform");expect(memory.text.en.length).toBeGreaterThan(0);expect(memory.text.de).toContain("Windows");}
  expect(check("Unknown",memory)).toBe(true);expect(check("Answer",table)).toBe(true);
 }
});

test("the schema accepts good facts, tables and unknowns and rejects every broken field",()=>{
 const facts={known:true,totalBytes:1,availableBytes:1,commitLimitBytes:2,commitAvailableBytes:2,loadPercent:50};
 const table={known:true,unreadable:1,rows:[{pid:4,parent:0,name:"System",commandLine:null,workingSetBytes:null,privateBytes:null,birthEpochMs:null},{pid:8,parent:4,name:"a.exe",commandLine:"a.exe --x",workingSetBytes:10,privateBytes:5,birthEpochMs:42}]};
 const unknown={known:false,reason:"host-call",call:"CreateToolhelp32Snapshot",error:5,detail:"",text:{en:"x",de:"y"}};
 expect(check("Facts",facts)).toBe(true);expect(check("Table",table)).toBe(true);expect(check("Unknown",unknown)).toBe(true);
 for(const broken of[{...facts,loadPercent:101},{...facts,totalBytes:-1},{...facts,extra:1},{...facts,known:false}])expect(check("Facts",broken)).toBe(false);
 for(const broken of[{...table,unreadable:-1},{...table,rows:[{pid:1}]},{...table,rows:[{...table.rows[1]!,commandLine:7}]}])expect(check("Table",broken)).toBe(false);
 for(const broken of[{...unknown,reason:"other"},{...unknown,text:{en:"x"}},{...unknown,known:true}])expect(check("Unknown",broken)).toBe(false);
 expect(check("Unknown",windowsMemoryUnknownV1("host-call","OpenProcess",5,"denied"))).toBe(true);
 expect(windowsMemoryUnknownV1("host-call","OpenProcess",5).text.de).toBe("der Windows-Aufruf OpenProcess schlug fehl (Fehler 5)");
});

test("the structure layout constants match the kernel32 headers",()=>{
 expect(L.memoryStatus).toEqual({size:64,load:4,totalPhysical:8,availablePhysical:16,totalPageFile:24,availablePageFile:32});
 expect(L.processEntry.size).toBe(568);expect(L.processEntry.size%8).toBe(0);expect(L.processEntry.executableName+L.processEntry.executableNameCharacters*2).toBeLessThanOrEqual(L.processEntry.size);
 expect(L.memoryCounters).toEqual({size:80,workingSet:16,privateUsage:72});expect(L.commandLine).toEqual({informationClass:60,unicodeStringSize:16,length:0,buffer:8,bufferBytes:65552});expect(L.commandLine.bufferBytes).toBe(L.commandLine.unicodeStringSize+32768*2);expect(L.snapshotProcesses).toBe(2);expect(L.queryLimitedInformation).toBe(0x1000);expect(BigInt(L.invalidHandle)).toBe(2n**64n-1n);
});

test("a fake kernel decodes the memory status and the process walk, counting unreadable processes and closing every handle",()=>{
 const closed:bigint[]=[];
 const memory=readWindowsMemoryV1({GlobalMemoryStatusEx:(buffer:Buffer)=>{const view=new DataView(buffer.buffer,buffer.byteOffset);expect(view.getUint32(0,true)).toBe(64);view.setUint32(4,48,true);view.setBigUint64(8,64n,true);view.setBigUint64(16,32n,true);view.setBigUint64(24,80n,true);view.setBigUint64(32,50n,true);return 1;},GetLastError:()=>0});
 expect(memory).toEqual({known:true,totalBytes:64,availableBytes:32,commitLimitBytes:80,commitAvailableBytes:50,loadPercent:48});
 expect(check("Facts",memory)).toBe(true);
 const unavailable=readWindowsMemoryV1({GlobalMemoryStatusEx:()=>0,GetLastError:()=>87});
 expect(unavailable).toMatchObject({known:false,reason:"host-call",call:"GlobalMemoryStatusEx",error:87});
 const procs=[{pid:4,parent:0,name:"System"},{pid:10,parent:4,name:"app.exe"}];let at=0;
 const put=(buffer:Buffer,index:number)=>{const view=new DataView(buffer.buffer,buffer.byteOffset),row=procs[index]!;view.setUint32(8,row.pid,true);view.setUint32(32,row.parent,true);[...row.name].forEach((char,offset)=>view.setUint16(44+offset*2,char.charCodeAt(0),true));view.setUint16(44+row.name.length*2,0,true);};
 const kernel={NtQueryInformationProcess:(_h:bigint,_c:number,buffer:Buffer)=>{const text=Buffer.from("app.exe --serve","utf16le"),view=new DataView(buffer.buffer,buffer.byteOffset);view.setUint16(0,text.length,true);view.setBigUint64(8,5000n+16n,true);text.copy(buffer,16);return 0;},address:()=>5000n,CreateToolhelp32Snapshot:()=>99n,Process32FirstW:(_h:bigint,buffer:Buffer)=>{at=0;put(buffer,0);return 1;},Process32NextW:(_h:bigint,buffer:Buffer)=>{at++;if(at>=procs.length)return 0;put(buffer,at);return 1;},OpenProcess:(_a:number,_i:number,pid:number)=>pid===4?0n:7n,K32GetProcessMemoryInfo:(_h:bigint,buffer:Buffer)=>{const view=new DataView(buffer.buffer,buffer.byteOffset);view.setBigUint64(16,4096n,true);view.setBigUint64(72,1024n,true);return 1;},GetSystemTimePreciseAsFileTime:()=>{},GetProcessTimes:()=>0,CloseHandle:(handle:bigint)=>{closed.push(handle);return 1;},GetLastError:()=>18};
 const table=readWindowsProcessesV1(kernel);
 expect(table).toEqual({known:true,unreadable:1,rows:[{pid:4,parent:0,name:"System",commandLine:null,workingSetBytes:null,privateBytes:null,birthEpochMs:null},{pid:10,parent:4,name:"app.exe",commandLine:"app.exe --serve",workingSetBytes:4096,privateBytes:1024,birthEpochMs:null}]});
 expect(check("Table",table)).toBe(true);expect(closed).toEqual([7n,99n]);
 const refused=readWindowsProcessesV1({...kernel,CreateToolhelp32Snapshot:()=>BigInt(L.invalidHandle),GetLastError:()=>5});
 expect(refused).toMatchObject({known:false,reason:"host-call",call:"CreateToolhelp32Snapshot",error:5});
});

test("the command line is the UNICODE_STRING NtQueryInformationProcess answers, decoded as the Python struct oracle packs it, and null on every refusal",()=>{
 const text="bun.exe C:\\semio\\📜️script.ts dev os",base=4096n;
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️oracle","🐍️.py")],{input:JSON.stringify({commandLines:[{text,base:Number(base)}]}),encoding:"utf8"});
 expect(run.stderr).toBe("");
 const out=JSON.parse(run.stdout) as {sizes:{unicode:number};commandLines:string[]},packed=Buffer.from(out.commandLines[0]!,"hex");
 expect(out.sizes.unicode).toBe(L.commandLine.unicodeStringSize);
 const kernelOf=(status:number,answer:Buffer,at:bigint=base)=>({address:()=>at,NtQueryInformationProcess:(_h:bigint,informationClass:number,buffer:Buffer,length:number)=>{expect(informationClass).toBe(60);expect(length).toBe(buffer.length);answer.copy(buffer,0,0,Math.min(answer.length,buffer.length));return status;}});
 const buffer=Buffer.alloc(L.commandLine.bufferBytes);
 expect(readWindowsCommandLineV1(kernelOf(0,packed),7n,buffer)).toBe(text);
 expect(readWindowsCommandLineV1(kernelOf(-1073741820,packed),7n,buffer)).toBeNull();
 expect(readWindowsCommandLineV1(kernelOf(0,packed,base+64n),7n,buffer)).toBeNull();
 expect(readWindowsCommandLineV1(kernelOf(0,packed),7n,Buffer.alloc(L.commandLine.unicodeStringSize+8))).toBeNull();
 const empty=Buffer.alloc(16);empty.writeBigUInt64LE(base+16n,8);
 expect(readWindowsCommandLineV1(kernelOf(0,empty),7n,buffer)).toBe("");
});

test("the existing Windows census grants birth only to its same open handle before the precise snapshot fence",()=>{
 const oracle=spawnSync("python3",["-I","-c","import json,sys\nf=json.load(sys.stdin); e=116444736000000000\nprint(json.dumps([(int(r['birthTicks'])-e)//10000 if not (r.get('refuse') or r.get('clockRefused') or int(r.get('exitTicks',0))) and e+10000<=int(r['birthTicks'])<int(f['snapshotTicks']) else None for r in f['cases']]))"],{input:JSON.stringify(births),encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 expect(JSON.parse(oracle.stdout)).toEqual(births.cases.map(row=>row.expectedEpochMs));
 for(const row of births.cases){
  const calls:string[]=[];
  const kernel={
   GetSystemTimePreciseAsFileTime:(buffer:Buffer)=>{calls.push("clock");if(!("clockRefused" in row))buffer.writeBigUInt64LE(BigInt(births.snapshotTicks));},
   CreateToolhelp32Snapshot:()=>{calls.push("snapshot");return 99n;},
   Process32FirstW:(_handle:bigint,buffer:Buffer)=>{buffer.writeUInt32LE(10,L.processEntry.processId);return 1;},
   Process32NextW:()=>0,
   OpenProcess:(_access:number,_inherit:number,pid:number)=>{calls.push(`open ${pid}`);return 7n;},
   K32GetProcessMemoryInfo:(handle:bigint,buffer:Buffer)=>{calls.push(`memory ${handle}`);buffer.writeBigUInt64LE(4096n,L.memoryCounters.workingSet);return 1;},
   GetProcessTimes:(handle:bigint,birth:Buffer,exit:Buffer)=>{calls.push(`birth ${handle}`);birth.writeBigUInt64LE(BigInt(row.birthTicks));exit.writeBigUInt64LE("exitTicks" in row?BigInt(row.exitTicks):0n);return "refuse" in row?0:1;},
   NtQueryInformationProcess:()=>-1,address:()=>0n,GetLastError:()=>18,
   CloseHandle:(handle:bigint)=>{calls.push(`close ${handle}`);return 1;},
  };
  const table=readWindowsProcessesV1(kernel);
  expect(table.known,row.name).toBe(true);
  if(!table.known)throw Error(row.name);
  expect(table.rows[0],row.name).toMatchObject({pid:10,workingSetBytes:4096,birthEpochMs:row.expectedEpochMs});
  expect(calls.slice(0,4),row.name).toEqual(["clock","snapshot","open 10","memory 7"]);
  expect(calls.slice(-2),row.name).toEqual(["close 7","close 99"]);
  expect(calls.filter(call=>call.startsWith("birth")).length,row.name).toBe("clockRefused" in row?0:1);
 }
});
