import {expect,test} from "bun:test";
import {posix} from "node:path";
import {Database} from "bun:sqlite";
import {createHostAvailableBytesV1,effectiveCgroupMemoryV1,observeTreeMegabytesV1,parseCpuQuotaCoresV1,parseLinuxCountersV1,parseProcStatusV1,readHostCoresV1,readHostCountersV1,readLinuxProcessTableV1,treeMegabytesV1,wholeHostProbeV1,type HostProbeV1} from "../../../📡️sampling/🟦️.ts";
import cpuControllers from "./🧫️fixtures/cpu-controller.json";
import pageSize from "./🧫️fixtures/page-size.json";
import availability from "./🧫️fixtures/mem-available.json";
import {hostCapacityErrorV1} from "../../../📏️decision/🟦️.ts";
import {parseLinuxAuxvPageBytesV1} from "../../../📡️sampling/🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";
import {hostCapacityDirectoryV1} from "../../../🎫️gate/🟦️.ts";

import controllerMounts from "./🧫️fixtures/controller-mount.json";
import cpuQuotas from "./🧫️fixtures/controller-cpu-quota.json";
import {linuxControllerV1,linuxControllerDirectoriesV1,linuxCpuQuotaV1} from "../../../📡️sampling/🐧️linux/🎛️controllers/🟦️.ts";

const v2Mount="15 9 0:27 / /sys/fs/cgroup rw - cgroup2 none rw";
const probe=(files:Record<string,string|null>):HostProbeV1=>({platform:"linux",run:async()=>{throw Error("no command expected on Linux");},read:async path=>files[path]??null});

test("Linux availability requires a measured and representable MemAvailable counter",async()=>{
 const unavailable=hostCapacityErrorV1("countersUnavailable").message;
 for(const row of availability.cases){
  const files={"/proc/meminfo":"MemTotal: 1048576 kB\n"+row.line+"\n","/proc/vmstat":"","/proc/self/cgroup":""};
  const sampled=readHostCountersV1(probe(files));
  if(row.bytes===null)await expect(sampled,row.name).rejects.toThrow(unavailable);
  else expect((await sampled).availableBytes,row.name).toBe(row.bytes);
  const read=(path:string)=>files[path as keyof typeof files]??null;
  expect(createHostAvailableBytesV1({platform:"linux",read,environment:{},notify:()=>{}})(),row.name).toBe(row.bytes??undefined);
 }
});

test("Linux swap traffic uses the base page length observed in the process auxiliary vector",async()=>{
 const files={"/proc/self/cgroup":"","/proc/meminfo":"MemAvailable: 8192 kB\nSwapTotal: 1024 kB\nSwapFree: 64 kB\n",
  "/proc/vmstat":`pswpout ${pageSize.swapOutPages}\npswpin ${pageSize.swapInPages}\n`};
 for(const row of pageSize.cases.filter(row=>row.arch!=="unknown-abi")){
  const bytes=new Uint8Array(row.entries.flat().length*row.wordBytes),view=new DataView(bytes.buffer);
  for(const [index,value] of row.entries.flat().entries()){
   if(row.wordBytes===4)view.setUint32(index*4,value,row.order==="LE");
   else view.setBigUint64(index*8,BigInt(value),row.order==="LE");
  }
  const parse=()=>parseLinuxAuxvPageBytesV1(bytes,row.wordBytes as 4|8,row.order==="LE");
  expect(parse(),row.name).toBe(row.pageBytes);
  const counters=await readHostCountersV1({...probe(files),linuxPageBytes:async()=>parse()});
  expect(counters.swappedOutBytes,row.name).toBe(row.swapBytes);
  expect(counters.availableBytes,row.name).toBe(8192*1024);
  expect(counters.swapUsedBytes,row.name).toBe(960*1024);
 }
 expect((await readHostCountersV1(probe(files))).swappedOutBytes).toBeNull();
 expect((await readHostCountersV1({...probe(files),linuxPageBytes:async()=>{throw Error("unavailable");}})).swappedOutBytes).toBeNull();
});

test("Linux controller mount and CFS quota agree with shared native vectors",()=>{
 for(const row of controllerMounts){
  const found=linuxControllerV1(row.membership,row.mounts,row.controller as "memory"|"cpu");
  if(row.unresolved)expect(found,row.name).toBe("unavailable");
  else if(row.absent)expect(found,row.name).toBe("absent");
  else{
   expect(found,row.name).toMatchObject({version:row.version,mount:row.mount,leaf:row.leaf});
   if(typeof found==="string")throw Error(row.name);
   const chain:string[]=[];
   for(let at=found.leaf;;at=posix.dirname(at)){
    chain.push(at);
    if(at===found.mount)break;
   }
   expect(linuxControllerDirectoriesV1(found),row.name).toEqual(chain);
  }
 }
 for(const row of cpuQuotas)expect(linuxCpuQuotaV1(row.version as 1|2,row.quota,row.period),row.name).toBe(row.unavailable?"unavailable":row.cores);
});

test("restricted Linux records never fall back to host availability or logical cores",async()=>{
 const mount="/resource/account",leaf=mount+"/job";
 const files:Record<string,string|null>={
  "/proc/meminfo":"MemAvailable: 8192 kB", "/proc/vmstat":"",
  "/proc/self/cgroup":"0::/work/job", "/proc/self/mountinfo":"15 9 0:27 /work /resource/account rw - cgroup2 none rw",
  [leaf+"/memory.max"]:"4096",[leaf+"/memory.current"]:"128",
  [mount+"/memory.max"]:"max",[leaf+"/cpu.max"]:"150000 100000",[mount+"/cpu.max"]:"max 100000",
 };
 const sync=()=>createHostAvailableBytesV1({platform:"linux",read:path=>files[path]??null,environment:{},notify:()=>{}})();
 expect((await readHostCountersV1(probe(files))).availableBytes).toBe(3968);
 expect(await readHostCoresV1(probe(files),16)).toBe(2);
 expect(sync()).toBe(3968);
 files[leaf+"/memory.current"]=null;
 expect((await readHostCountersV1(probe(files))).availableBytes).toBe(0);
 expect(sync()).toBe(0);
 files[leaf+"/memory.max"]=null;
 await expect(readHostCountersV1(probe(files))).rejects.toThrow();
 expect(sync()).toBeUndefined();
 files[mount+"/cgroup.subtree_control"]="";
 expect((await readHostCountersV1(probe(files))).availableBytes).toBe(8192*1024);
 files[leaf+"/cpu.max"]=null;
 expect(await readHostCoresV1(probe(files),16)).toBe(16);
 files[mount+"/cgroup.subtree_control"]="memory cpu";
 await expect(readHostCoresV1(probe(files),16)).rejects.toThrow();
 await expect(readHostCountersV1(probe(files))).rejects.toThrow();
 files["/proc/self/mountinfo"]=null;
 await expect(readHostCoresV1(probe(files),16)).rejects.toThrow();
 expect(sync()).toBeUndefined();
 const whole=wholeHostProbeV1({...probe(files),read:async path=>{
  if(path==="/proc/self/cgroup"||path==="/proc/self/mountinfo")throw Error(path);
  return files[path]??null;
 }});
 expect((await readHostCountersV1(whole)).availableBytes).toBe(8192*1024);
 expect(await readHostCoresV1(whole,16)).toBe(16);
});

test("cgroup capacity and remaining room independently match recursive limits computed by SQLite",()=>{
 const db=new Database(":memory:");
 const bounds=db.query(`with levels as (select trim(json_extract(value,'$.maximum')) as cap,trim(json_extract(value,'$.current')) as used from json_each(?)),
   finite as (select cast(cap as integer) as cap,case when used<>'' and used not glob '*[^0-9]*' then cast(used as integer) end as used
     from levels where cap<>'' and cap not glob '*[^0-9]*' and cast(cap as integer)<4611686018427387904)
   select min(cap) as "limit",min(case when used is null then 0 else max(0,cap-used) end) as room from finite`);
 try {
  for(const row of fixture.effective){
   expect(bounds.get(JSON.stringify(row.levels)),row.name).toEqual(row.expect);
   expect(effectiveCgroupMemoryV1(row.levels),row.name).toEqual(row.expect);
  }
 } finally { db.close(); }
});

test("a container limit lowers the available memory through the whole read path and the Linux image count stays unknown",async()=>{
 const counters=await readHostCountersV1(probe({
  "/proc/meminfo":"MemTotal: 32768000 kB\nMemAvailable: 20971520 kB\nSwapTotal: 0 kB\nSwapFree: 0 kB\n","/proc/vmstat":"pswpout 0\n","/proc/sys/fs/file-nr":"100\t0\t1000\n",
  "/proc/self/mountinfo":v2Mount,"/proc/self/cgroup":"0::/user.slice/limited.scope\n","/sys/fs/cgroup/user.slice/limited.scope/memory.max":"max\n","/sys/fs/cgroup/user.slice/limited.scope/memory.current":"1\n",
  "/sys/fs/cgroup/user.slice/memory.max":"4294967296\n","/sys/fs/cgroup/user.slice/memory.current":"1073741824\n","/sys/fs/cgroup/memory.max":null,"/proc/mounts":"/dev/loop1 /snap/a/1 squashfs ro 0 0\n"
 }));
 expect(counters.constrainedBytes).toBe(4294967296);expect(counters.availableBytes).toBe(3221225472);
 expect(parseLinuxCountersV1("MemAvailable: 33 kB\n","","",{limit:null,room:null},null).openFiles).toBeNull();
});

test("the usable cores follow the tightest cgroup CPU quota, and other platforms report the logical cores",async()=>{
 for(const row of fixture.cpu)expect(parseCpuQuotaCoresV1(row.rows),JSON.stringify(row.rows)).toBe(row.cores);
 const files={"/proc/self/mountinfo":v2Mount,"/proc/self/cgroup":"0::/a/b\n","/sys/fs/cgroup/a/b/cpu.max":"max 100000\n","/sys/fs/cgroup/a/cpu.max":"250000 100000\n","/sys/fs/cgroup/cpu.max":null};
 expect(await readHostCoresV1(probe(files),16)).toBe(3);expect(await readHostCoresV1(probe(files),2)).toBe(2);
 expect(await readHostCoresV1(probe({"/proc/self/cgroup":""}),16)).toBe(16);expect(await readHostCoresV1({...probe(files),platform:"darwin"},16)).toBe(16);expect(await readHostCoresV1({...probe(files),platform:"win32"},16)).toBe(16);
});

test("the process tree reads /proc without any external tool: status rows, the listing noise skipped, a vanished process ignored",async()=>{
 for(const row of fixture.status)expect(parseProcStatusV1(row.pid,row.text),String(row.pid)).toEqual(row.row??undefined);
 const files=fixture.tree.files as Record<string,string>,read=async(path:string)=>files[path]??null,list=async()=>fixture.tree.listing;
 const rows=await readLinuxProcessTableV1(read,list);expect(rows.map(row=>row.pid).sort((a,b)=>a-b)).toEqual([1,10,11,12,13]);
 expect(treeMegabytesV1(rows,fixture.tree.root)).toBe(fixture.tree.megabytes);expect(treeMegabytesV1(rows,fixture.tree.absent)).toBeNull();
 const run=async()=>{throw Error("ps is not used on Linux");};
 expect(await observeTreeMegabytesV1(fixture.tree.root,run,"linux",{read,list},undefined,"resident")).toBe(fixture.tree.megabytes);
 expect(await observeTreeMegabytesV1(fixture.tree.root,run,"win32",{read,list},undefined,"resident")).toBeNull();
});

test.skipIf(process.platform!=="linux")("on a real Linux host the observed tree of a child equals what ps reports for it",async()=>{
 const child=Bun.spawn(["sleep","5"],{stdout:"ignore",stderr:"ignore"});try{
  await Bun.sleep(100);
  const observed=await observeTreeMegabytesV1(process.pid,undefined,undefined,undefined,undefined,"resident"),ps=Bun.spawnSync(["ps","-A","-o","pid=,ppid=,rss="],{stdout:"pipe"}).stdout.toString();
  const rows=ps.trim().split("\n").map(line=>line.trim().split(/\s+/u).map(Number)),mine=new Set([process.pid]);let grew=true;while(grew){grew=false;for(const[pid,parent]of rows)if(!mine.has(pid!)&&mine.has(parent!)){mine.add(pid!);grew=true;}}
  const expected=Math.floor(rows.filter(([pid])=>mine.has(pid!)).reduce((sum,[,,rss])=>sum+rss!,0)/1024);
  expect(Math.abs(observed!-expected)).toBeLessThanOrEqual(8);
 }finally{child.kill();}
});

test("the machine-wide gate directory follows each platform's per-user cache and ignores a relative XDG cache home",()=>{
 const tail=["semio","host-capacity"];
 expect(hostCapacityDirectoryV1({},"linux","/home/u")).toBe(["/home/u/.cache",...tail].join("/"));
 expect(hostCapacityDirectoryV1({XDG_CACHE_HOME:"/var/cache/u"},"linux","/home/u")).toBe(["/var/cache/u",...tail].join("/"));
 expect(hostCapacityDirectoryV1({XDG_CACHE_HOME:"relative/cache"},"linux","/home/u")).toBe(["/home/u/.cache",...tail].join("/"));
 expect(hostCapacityDirectoryV1({XDG_CACHE_HOME:""},"linux","/home/u")).toBe(["/home/u/.cache",...tail].join("/"));
 expect(hostCapacityDirectoryV1({},"darwin","/Users/u")).toBe(["/Users/u/Library/Caches",...tail].join("/"));
});

test("synchronous and asynchronous admission readers obey both nested memory bounds",async()=>{
 const files:Record<string,string>={
  "/proc/meminfo":"MemTotal: 32768 kB\nMemAvailable: 8192 kB\n","/proc/vmstat":"pswpout 0\n",
  "/proc/self/mountinfo":v2Mount,"/proc/self/cgroup":"0::/parent/child\n","/sys/fs/cgroup/parent/child/memory.max":"4096",
  "/sys/fs/cgroup/parent/child/memory.current":"100","/sys/fs/cgroup/parent/memory.max":"16384",
  "/sys/fs/cgroup/parent/memory.current":"16000"
 };
 const read=(path:string)=>files[path]??null;
 const observed=await readHostCountersV1(probe(files));
 expect(observed.constrainedBytes).toBe(4096);
 expect(observed.availableBytes).toBe(384);
 expect(createHostAvailableBytesV1({platform:"linux",read,environment:{}})()).toBe(384);
});

test("hybrid hosts use the hierarchy that owns the CPU controller independently of memory",async()=>{
 const db=new Database(":memory:");
 try {
  for(const row of cpuControllers){
   const files:Record<string,string|null>={"/proc/self/cgroup":row.membership,"/proc/self/mountinfo":row.base==="/sys/fs/cgroup"?v2Mount:`15 9 0:27 ${row.path} ${row.base+row.path} rw - cgroup none rw,cpu,cpuacct`};
   const dir=row.base+row.path;
   if(row.base==="/sys/fs/cgroup"){files[dir+"/cpu.max"]=row.quota+" "+row.period;files["/sys/fs/cgroup/cgroup.subtree_control"]="cpu";files["/sys/fs/cgroup/cpu/cpu.max"]="max 100000";}
   else{files[dir+"/cpu.cfs_quota_us"]=String(row.quota);files[dir+"/cpu.cfs_period_us"]=String(row.period);}
   expect(db.query("select min(?,(?+?-1)/?) as cores").get(row.logical,row.quota,row.period,row.period)).toEqual({cores:row.cores});
   expect(await readHostCoresV1(probe(files),row.logical)).toBe(row.cores);
  }
 } finally { db.close(); }
});
