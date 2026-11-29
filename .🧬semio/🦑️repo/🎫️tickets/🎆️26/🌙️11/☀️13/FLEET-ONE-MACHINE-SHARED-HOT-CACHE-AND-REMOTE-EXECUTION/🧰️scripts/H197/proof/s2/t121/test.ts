/** 🧱️ Contract: every worker tells the fleet what its `.cache/b` partitions hold (files, logical and allocated bytes, biggest holders) in its store record, within a budget, so a full partition of a machine nobody can reach is read from the store. The independent oracle is the Python standard library walking the same tree.
 * @see ../🟦️.ts */
import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,utimesSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{validateJsonSchemaSubset}from"../../../../../../../../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from"../m122.json"with{type:"json"};
import{PARTITION_CENSUS_POLICY_V1 as policy,createPartitionCensusMirrorV1,partitionCensusV1}from"../m120.ts";

const build=():string=>{
 const root=mkdtempSync(join(tmpdir(),"partition-census-")),put=(path:string,size:number)=>{mkdirSync(join(root,path,".."),{recursive:true});writeFileSync(join(root,path),Buffer.alloc(size,1));};
 put(".cache/b/l/m/data/a.sqlite",8192);put(".cache/b/l/m/data/b.sqlite",100);put(".cache/b/l/m/claims/c",1);put(".cache/b/l/s/x/y",5000);put(".cache/b/r/big/one/f",70000);put(".cache/b/r/big/two/g",4096);put(".cache/b/r/small/h",0);
 return root;
};
const oracle=(root:string):Record<string,{files:number;bytes:number;allocated:number}>=>{
 const run=spawnSync("python3",["-I","-c","import json,os,sys\nbase=os.path.join(sys.argv[1],'.cache','b');out={}\nfor name in sorted(os.listdir(base)):\n f=b=a=0\n for d,ds,fs in os.walk(os.path.join(base,name)):\n  for x in fs:\n   s=os.lstat(os.path.join(d,x)).st_size;f+=1;b+=s;a+=-(-s//4096)*4096\n out[name]={'files':f,'bytes':b,'allocated':a}\nprint(json.dumps(out))",root],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 return JSON.parse(run.stdout);
};

test("the census agrees with an independent walk on files, bytes and allocated bytes, and names the biggest holders first",async()=>{
 const root=build();
 try{
  const record=await partitionCensusV1(root,{origin:"g1-test",platform:"win32"}),expected=oracle(root);
  expect(record.partitions.map(row=>row.name)).toEqual(Object.keys(expected));
  for(const row of record.partitions){expect([row.files,row.bytes,row.allocatedBytes]).toEqual([expected[row.name]!.files,expected[row.name]!.bytes,expected[row.name]!.allocated]);expect(row.partial).toBe(false);}
  const rust=record.partitions.find(row=>row.name==="r")!;
  expect(rust.top[0]!.path).toBe("big/one");expect(rust.top[0]!.allocatedBytes).toBe(73728);
  expect(record.partitions.find(row=>row.name==="l")!.top.map(row=>row.path)).toContain("m/data");
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("an entry budget cuts a partition short and says so instead of walking on",async()=>{
 const root=build();
 try{
  const record=await partitionCensusV1(root,{origin:"g1-test",entryBudget:3});
  expect(record.partitions.some(row=>row.partial)).toBe(true);
  for(const row of record.partitions)expect(row.files+row.directories).toBeLessThanOrEqual(3);
  const stopped=await partitionCensusV1(root,{origin:"g1-test",signal:AbortSignal.abort()});
  expect(stopped.partitions.every(row=>row.partial)).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a huge partition never starves the next ones, and the folders outside the partitions are counted with the volume facts",async()=>{
 const root=build(),put=(path:string,size:number)=>{mkdirSync(join(root,path,".."),{recursive:true});writeFileSync(join(root,path),Buffer.alloc(size,1));};
 put(".cache/b/a/f1",1);put(".cache/b/a/f2",1);put(".cache/b/a/f3",1);put(".cache/b/a/f4",1);put(".cache/other/x/y",100);put("target/debug/big",9000);put("node_modules/p/i.js",10);
 try{
  const record=await partitionCensusV1(root,{origin:"g1-test",entryBudget:2,volume:()=>({freeBytes:1,totalBytes:2,freeInodes:3,totalInodes:4})});
  const names=record.partitions.map(row=>row.name);
  expect(names).toEqual(["a","l","r","cache/other","root/node_modules","root/target"]);
  expect(record.partitions.find(row=>row.name==="a")!.partial).toBe(true);
  expect(record.partitions.find(row=>row.name==="r")!.directories).toBeGreaterThan(0);
  const target=record.partitions.find(row=>row.name==="root/target")!;
  expect(target.files).toBe(1);expect(target.bytes).toBe(9000);expect(target.partial).toBe(false);
  expect(record.volume).toEqual({freeBytes:1,totalBytes:2,freeInodes:3,totalInodes:4});
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a holder is named down to the ticket folder, not only two levels below the root",async()=>{
 const root=build(),put=(path:string,size:number)=>{mkdirSync(join(root,path,".."),{recursive:true});writeFileSync(join(root,path),Buffer.alloc(size,1));};
 put(".semio/repo/tickets/26/BIG-TICKET/out/blob",50000);put(".semio/repo/tickets/26/SMALL/x",10);
 try{
  const row=(await partitionCensusV1(root,{origin:"g1-test"})).partitions.find(entry=>entry.name==="root/.semio")!;
  expect(row.top[0]!.path).toBe("repo/tickets/26/BIG-TICKET/out");expect(row.top[0]!.bytes).toBe(50000);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the mirror publishes a valid record after the first delay, not again before the interval, and never without a store",async()=>{
 const root=build(),store=mkdtempSync(join(tmpdir(),"partition-store-"));
 try{
  let at=1_000_000;const mirror=createPartitionCensusMirrorV1({root,store,origin:"g1-test",now:()=>at}),file=join(store,"v1","origins","g1-test",policy.fileName);
  expect(await mirror.tick()).toBe(false);expect(existsSync(file)).toBe(false);
  at+=policy.firstDelayMilliseconds;
  expect(await mirror.tick()).toBe(true);
  const written=JSON.parse(readFileSync(file,"utf8"));expect(written.origin).toBe("g1-test");expect(written.partitions.length).toBe(2);
  at+=policy.intervalMilliseconds-1;expect(await mirror.tick()).toBe(false);
  at+=1;expect(await mirror.tick()).toBe(true);
  expect(await createPartitionCensusMirrorV1({root,store:undefined,origin:"x",now:()=>at+10**9}).tick()).toBe(false);
 }finally{rmSync(root,{recursive:true,force:true});rmSync(store,{recursive:true,force:true});}
});

test("a partition reports the capacity its image.json was born with, so fullness is readable",async()=>{
 const root=build();
 try{
  writeFileSync(join(root,".cache/b/r/image.json"),JSON.stringify({version:1,maximumPhysicalBytes:67108864}));
  const record=await partitionCensusV1(root,{origin:"g1-test"});
  expect(record.partitions.find(row=>row.name==="r")!.capacityBytes).toBe(67108864);
  expect(record.partitions.find(row=>row.name==="l")!.capacityBytes).toBeUndefined();
  const run=spawnSync("python3",["-I","-c","import json,sys;print(json.load(open(sys.argv[1]))['maximumPhysicalBytes'])",join(root,".cache/b/r/image.json")],{encoding:"utf8"});
  expect(Number(run.stdout)).toBe(67108864);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the census buckets the bytes of every partition by last use (modification time) like an independent walk, and leaves the backing file of the image out",async()=>{
 const root=mkdtempSync(join(tmpdir(),"partition-census-age-")),now=Date.now(),minute=60000,hour=60*minute,day=24*hour;
 const put=(path:string,size:number,age:number)=>{mkdirSync(join(root,path,".."),{recursive:true});writeFileSync(join(root,path),Buffer.alloc(size,1));const at=new Date(now-age);utimesSync(join(root,path),at,at);};
 put(".cache/b/r/a/in-use",1000,minute);put(".cache/b/r/a/hourly",2000,30*minute);put(".cache/b/r/b/six",4000,5*hour);put(".cache/b/r/b/daily",8000,20*hour);put(".cache/b/r/c/weekly",16000,3*day);put(".cache/b/r/c/old",32000,30*day);put(".cache/b/r/fixed.dmg",64000,30*day);put(".cache/b/g/x",500,10*minute-1000);put(".cache/b/g/y",700,10*minute+1000);
 try{
  const record=await partitionCensusV1(root,{origin:"g1-test",now:()=>now}),run=spawnSync("python3",["-I","-c","import json,os,sys\nnow=int(sys.argv[2]);bounds=[600000,3600000,21600000,86400000,604800000];out={}\nbase=os.path.join(sys.argv[1],'.cache','b')\nfor name in sorted(os.listdir(base)):\n buckets=[0]*6\n for d,ds,fs in os.walk(os.path.join(base,name)):\n  for x in fs:\n   if d==os.path.join(base,name) and x=='fixed.dmg': continue\n   s=os.lstat(os.path.join(d,x));age=max(0,now-s.st_mtime_ns//1000000);b=next((i for i,v in enumerate(bounds) if age<=v),5);buckets[b]+=s.st_size\n out[name]=buckets\nprint(json.dumps(out))",root,String(now)],{encoding:"utf8"});
  expect(run.status,run.stderr).toBe(0);
  const expected=JSON.parse(run.stdout) as Record<string,number[]>;
  for(const row of record.partitions){expect(row.ageBytes,row.name).toEqual(expected[row.name]);expect(row.ageBytes!.reduce((sum,value)=>sum+value,0)).toBe(row.bytes-(row.name==="r"?64000:0));}
  expect(record.partitions.find(row=>row.name==="r")!.ageBytes).toEqual([1000,2000,4000,8000,16000,32000]);
  expect(record.partitions.find(row=>row.name==="g")!.ageBytes).toEqual([500,700,0,0,0,0]);
  expect(validateJsonSchemaSubset(schema.definitions.Record,JSON.parse(JSON.stringify(record)),schema)).toEqual([]);
 }finally{rmSync(root,{recursive:true,force:true});}
});
