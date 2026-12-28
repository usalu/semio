/** 🛡️ Contract: content of a partition moves only while the shared check answers free before and after; otherwise it stays or goes back and one bilingual line says who is in the way; the decisions equal an independent Python model. The real case uses a temporary folder and a child process of its own.
 * @see ../🟦️.ts
 * @see ./🔣️.json */
import{expect,test}from"bun:test";
import{spawn,spawnSync}from"node:child_process";
import{existsSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,renameSync,rmSync,statSync,utimesSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import Ajv from"ajv";
import{testPythonV1}from"../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import{leaseDatabaseNameV1,PARTITION_USE_POLICY_V1,systemPartitionPortsV1,type PartitionPortsV1,type PartitionUseV1}from"../../🔎️holders/🟨️.mjs";
import{guardedPartitionMoveV1,partitionHoldsNoLooseFilesV1,partitionNameTakenV1,restorePartitionEntryV1,systemPartitionMovePortsV1,type PartitionMovePortsV1}from"../🟦️.ts";
import schema from"../🧬️schema/🔣️.json";
import cases from"./🔣️.json";
import leases from"./🔒️leases.json";
import ages from"./🕰️ages.json";

const from="/w/.cache/b/p",to="/w/.cache/b/p-stranded-1",CLOCK=5000;
type Case=Readonly<{id:string;own?:string;noLooseFiles?:boolean;answers:readonly PartitionUseV1[];taken:readonly string[];backFails?:boolean;calls:readonly string[];moved:boolean;key?:string;values?:object;en?:string;de?:string}>;
const rows=cases as unknown as readonly Case[];
const run=(row:Case)=>{
 const calls:string[]=[],lines:string[]=[],asked:unknown[]=[];let question=0;
 const ports:PartitionMovePortsV1={use:request=>{asked.push(request);return row.answers[question++]!;},now:()=>CLOCK,say:line=>lines.push(line)};
 const answer=guardedPartitionMoveV1({from,to,own:row.own,noLooseFiles:row.noLooseFiles,move:()=>{calls.push("move");},back:()=>{calls.push("back");if(row.backFails)throw Error("no");},taken:()=>row.taken},ports);
 return{calls,lines,asked,answer};
};

test("every case moves, stays or goes back as declared and says one line in both languages",()=>{
 const validate=new Ajv({strict:false}).compile({...schema,$ref:"#/definitions/Case"});
 for(const row of rows){
  expect(validate(row),row.id).toBe(true);
  const{calls,lines,asked,answer}=run(row);
  expect({id:row.id,calls,...answer}).toEqual({id:row.id,calls:[...row.calls],moved:row.moved,...row.key===undefined?{}:{key:row.key,values:row.values}} as never);
  const own=row.own===undefined?{}:{own:row.own};
  expect(asked,row.id).toStrictEqual([{paths:[from],...own,...row.noLooseFiles?{writesSinceMs:CLOCK+1}:{}},{paths:[from,to],...own,writesSinceMs:CLOCK+1}].slice(0,row.answers.length));
  expect(lines.length,row.id).toBe(row.moved?0:1);
  const[en,de]=(lines[0]??" / ").split(" / ");
  if(row.en)expect(en,row.id).toBe(row.en);
  if(row.de)expect(de,row.id).toBe(row.de);
 }
});

type LeaseCase=Readonly<{id:string;own:boolean;leases:readonly Readonly<{resource:string;open:readonly(number|string)[];tickets:number}>[];state:"free"|"in-use"}>;
const leaseRows=leases as unknown as readonly LeaseCase[];
const asked=(row:LeaseCase):string=>{
 const root=realpathSync(mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"semio-move-"))),partition=join(root,".cache","b","p"),directory=join(root,".cache","b","c"),open:{pid:number;command:string;fd:string;path:string}[]=[];
 try{
  mkdirSync(partition,{recursive:true});mkdirSync(directory,{recursive:true});
  for(const lease of row.leases){
   const resource=lease.resource.replace("{partition}",partition),database=join(directory,leaseDatabaseNameV1(resource)),queue=database.replace(/\.sqlite$/u,".queue");
   writeFileSync(database,resource);
   for(const holder of lease.open)open.push({pid:holder==="self"?process.pid:holder as number,command:"repo",fd:"3",path:database});
   if(lease.tickets){mkdirSync(queue,{recursive:true});for(let at=0;at<lease.tickets;at++)writeFileSync(join(queue,"ticket-"+at),"");}
  }
  const machine:PartitionPortsV1={...systemPartitionPortsV1,platform:"darwin",open:()=>({rows:open}),written:()=>({quiet:true})};
  return systemPartitionMovePortsV1(undefined,machine).use({paths:[partition],...row.own?{own:"native-fixed-image:"+partition}:{}}).state;
 }finally{rmSync(root,{recursive:true,force:true});}
};

test("only the lease the mover names, with whoever waits for it, is left out; every other lease below the partition counts",()=>{
 if(process.platform==="win32")return;
 const validate=new Ajv({strict:false}).compile({...schema,$ref:"#/definitions/Lease"});
 for(const row of leaseRows){expect(validate(row),row.id).toBe(true);expect(asked(row),row.id).toBe(row.state);}
});

type AgeCase=Readonly<{id:string;files:Readonly<Record<string,"fresh"|"old"|null>>;held:string|null;mounted:boolean;noLooseFiles:boolean;state:"moves"|"stays"}>;
const ageRows=ages as unknown as readonly AgeCase[];

test("without a loose file only somebody present counts; with loose files their age decides and never that of the image",()=>{
 if(process.platform==="win32")return;
 for(const row of ageRows){
  const root=realpathSync(mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"semio-move-"))),directory=join(root,"p"),target=join(root,"q");
  try{
   mkdirSync(directory);
   for(const[path,age]of Object.entries(row.files)){const at=join(directory,path);mkdirSync(age===null?at:join(at,".."),{recursive:true});if(age!==null){writeFileSync(at,"x");if(age==="old"){const then=new Date(Date.now()-3_600_000);utimesSync(at,then,then);}}}
   const open=row.held===null?[]:[{pid:16,command:"repo",fd:"3",path:join(directory,row.held)}],machine:PartitionPortsV1={...systemPartitionPortsV1,platform:"darwin",open:()=>({rows:open})};
   const bare=partitionHoldsNoLooseFilesV1(directory,[],path=>row.mounted&&path===join(directory,"m")?-1:statSync(path).dev);
   expect(bare,row.id).toBe(row.noLooseFiles);
   const answer=guardedPartitionMoveV1({from:directory,to:target,noLooseFiles:bare,move:()=>renameSync(directory,target),back:()=>renameSync(target,directory),taken:()=>partitionNameTakenV1(directory)?[directory]:[]},systemPartitionMovePortsV1(undefined,machine));
   expect(answer.moved?"moves":"stays",row.id).toBe(row.state);
  }finally{rmSync(root,{recursive:true,force:true});}
 }
});

test("the decisions equal an independent Python model",()=>{
 const result=spawnSync(testPythonV1()??"python3",["-I",join(import.meta.dir,"🐍️.py"),String(PARTITION_USE_POLICY_V1.quietMilliseconds),from,to,String(CLOCK)],{input:JSON.stringify({moves:rows,leases:leaseRows,ages:ageRows}),encoding:"utf8"});
 expect(result.status,result.stderr).toBe(0);
 expect(JSON.parse(result.stdout)).toEqual({moves:rows.map(row=>{const{calls,asked,answer}=run(row);return{asked,calls,...answer};}),leases:leaseRows.map(row=>row.state),ages:ageRows.map(row=>({noLooseFiles:row.noLooseFiles,state:row.state}))});
});

test("an entry goes back only where its old name is free: a file that was created again is never replaced",()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"semio-move-"));
 try{
  const old=join(root,"old"),moved=join(root,"moved");
  writeFileSync(moved,"moved");writeFileSync(old,"new");
  expect(()=>restorePartitionEntryV1(moved,old)).toThrow("EEXIST");
  expect([readFileSync(old,"utf8"),readFileSync(moved,"utf8")]).toEqual(["new","moved"]);
  rmSync(old);restorePartitionEntryV1(moved,old);
  expect([readFileSync(old,"utf8"),existsSync(moved)]).toEqual(["moved",false]);
  mkdirSync(moved);expect(()=>restorePartitionEntryV1(moved,old)).toThrow();
  mkdirSync(join(root,"full","kept"),{recursive:true});expect(()=>restorePartitionEntryV1(moved,join(root,"full"))).toThrow();
 }finally{rmSync(root,{recursive:true,force:true});}
});

/** 🧍️ A process of its own that acquires the lease, says so and releases it. */
const WAITER="const[module,directory,resource,queued]=process.argv.slice(1);const leases=await import(module);const lease=await leases[queued==='queued'?'acquireQueuedResourceLease':'acquireResourceLease']({directory,resource,mode:'exclusive',owner:'waiter'+process.pid,signal:new AbortController().signal,onWait:()=>{process.stdout.write('waiting;');}});process.stdout.write('got;');lease.release();process.exit(0);";

test("the real lease: its holder is free to move while others wait for it, and keeps the lease",async()=>{
 if(process.platform==="win32"||spawnSync("lsof",["-v"]).error!==undefined)return;
 const root=realpathSync(mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"semio-move-"))),partition=join(root,".cache","b","p"),directory=join(root,".cache","b","c"),resource="native-fixed-image:"+partition,module=join(import.meta.dir,"..","..","🟦️.ts");
 const saved=process.env.SEMIO_LEASE_REGISTRY_DIRECTORY;process.env.SEMIO_LEASE_REGISTRY_DIRECTORY=join(root,"registry");
 mkdirSync(partition,{recursive:true});mkdirSync(directory,{recursive:true});
 const{acquireQueuedResourceLease}=await import("../../🟦️.ts"),lease=await acquireQueuedResourceLease({directory,resource,mode:"exclusive",owner:"holder",signal:new AbortController().signal});
 const waiters=["queued","plain"].map(kind=>{const child=spawn(process.execPath,["-e",WAITER,module,directory,resource,kind],{stdio:["ignore","pipe","inherit"],env:{...process.env}}),said={text:""};child.stdout!.on("data",chunk=>{said.text+=String(chunk);});return{child,said};});
 const until=async(done:()=>boolean)=>{const end=Date.now()+30_000;while(!done()){if(Date.now()>end)throw Error("waiter silent");await Bun.sleep(50);}};
 try{
  await until(()=>waiters.every(row=>row.said.text.includes("waiting;")));
  const ports=systemPartitionMovePortsV1();
  expect(ports.use({paths:[partition],own:resource})).toEqual({state:"free"});
  expect(ports.use({paths:[partition]})).toMatchObject({state:"in-use",holders:[{by:"lease"}]});
  await Bun.sleep(1500);
  expect(waiters.map(row=>row.said.text.includes("got;"))).toEqual([false,false]);
  lease.release();
  await until(()=>waiters.every(row=>row.said.text.includes("got;")));
 }finally{lease.release();for(const row of waiters)row.child.kill("SIGKILL");if(saved===undefined)delete process.env.SEMIO_LEASE_REGISTRY_DIRECTORY;else process.env.SEMIO_LEASE_REGISTRY_DIRECTORY=saved;rmSync(root,{recursive:true,force:true});}
},50_000);
test("a file a child of this test holds open keeps the content in place; once it is gone and quiet the content moves",async()=>{
 if(process.platform==="win32"||spawnSync("lsof",["-v"]).error!==undefined)return;
 const root=realpathSync(mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"semio-move-"))),directory=join(root,"p"),content=join(directory,"m","x"),target=join(root,"p-stranded-1"),lines:string[]=[];
 mkdirSync(join(directory,"m"),{recursive:true});writeFileSync(content,"held");const old=new Date(Date.now()-3_600_000);utimesSync(content,old,old);
 const child=spawn(process.execPath,["-e","require('node:fs').openSync(process.argv[1]);process.stdout.write('open');setInterval(()=>{},1000);",content],{stdio:["ignore","pipe","inherit"]});
 const move=()=>guardedPartitionMoveV1({from:directory,to:target,move:()=>renameSync(join(directory,"m"),target),back:()=>renameSync(target,join(directory,"m")),taken:()=>partitionNameTakenV1(join(directory,"m"))?[join(directory,"m")]:[]},systemPartitionMovePortsV1(line=>lines.push(line)));
 try{
  await new Promise(resolve=>child.stdout!.once("data",resolve));
  expect(move()).toMatchObject({moved:false,key:"content-stays-process",values:{pid:child.pid}});
  expect(existsSync(content)).toBe(true);expect(existsSync(target)).toBe(false);expect(lines.length).toBe(1);
  const gone=new Promise(resolve=>child.once("exit",resolve));child.kill("SIGKILL");await gone;
  expect(move()).toEqual({moved:true});
  expect(existsSync(join(target,"x"))).toBe(true);
 }finally{child.kill("SIGKILL");rmSync(root,{recursive:true,force:true});}
},60000);
