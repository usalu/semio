/** 🧲️ Contract: a partition that only its own attached disk image holds is detached and goes; one that another live process or a live lease holds stays attached and whole, also beside its own image; a device number that went to another image is left alone; what the collection does not take keeps its image; every detach and refusal is said in both languages; a dry run detaches nothing. The vectors are language-agnostic and the Python reading gives the same answers.
 * @see ../🟦️.ts
 * @see ../🧪️vectors.json */
import{afterEach,expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{existsSync,mkdirSync,mkdtempSync,readdirSync,realpathSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{detachOwnImagesV1,ownImageLineV1}from"../🟦️.ts";
import{collectRepositoryPartitionsV1,REPOSITORY_PARTITIONS_POLICY_V1,type RepositoryPartitionsPortsV1}from"../../🟦️.ts";
import type{ImageDetachPortsV1,ImageRowV1}from"../../../../../../../../../🔨️modules/🏃️process/💿️image-detach/🟦️.ts";
import{emergencyLeaseNameV1,emergencyPortsV1}from"../../../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🚨️emergency/🟨️.mjs";
import type{EmergencyOpenV1,EmergencyPortsV1}from"../../../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🚨️emergency/🟨️.d.mts";
import vectors from"../🧪️vectors.json"with{type:"json"};

const GIB=2**30,policy=REPOSITORY_PARTITIONS_POLICY_V1,scratch:string[]=[],folders:Readonly<Record<string,string>>={products:"p",nx:"n",diagnostics:"o",rust:"r"};
afterEach(()=>{for(const path of scratch.splice(0))rmSync(path,{recursive:true,force:true});});
type CaseV1=Readonly<{name:string;attached:readonly string[]|null;rows:readonly Readonly<{command:string;fd?:string;path:string}>[]|null;lease?:string;refused?:boolean;deviceless?:boolean;renumbered?:boolean;late?:boolean;bytes?:Readonly<Record<string,number>>;target?:number;expect:readonly string[]}>;
const cases=vectors.detachments as readonly CaseV1[];
const file=(path:string,bytes=100_000)=>{mkdirSync(dirname(path),{recursive:true});writeFileSync(path,Buffer.alloc(bytes,1));};

const world=(sample:CaseV1,sizes:Readonly<Record<string,number>>={})=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"own-image-")));scratch.push(root);
 const base=join(root,".cache","b"),calls:string[]=[],names=["p","n","o","r","l","t"],device=(name:string)=>`/dev/disk${40+names.indexOf(name)}`;let attached=sample.attached,reads=0;
 for(const name of names)file(join(base,name,"m","a.bin"),sizes[name]);
 for(const name of attached??[])file(join(base,name,"fixed.dmg"));
 mkdirSync(join(root,".r","u"),{recursive:true});
 const leases=join(root,policy.nativeRoot,...(policy as unknown as{leaseDirectory:readonly string[]}).leaseDirectory);mkdirSync(leases,{recursive:true});
 const rows:EmergencyOpenV1[]|null=sample.rows===null?null:sample.rows.map((row,index)=>({pid:900+index,command:row.command==="helper"?vectors.helper:row.command,...row.fd===undefined?{}:{fd:row.fd},path:join(base,...row.path.split("/"))}));
 if(sample.lease!==undefined){const resource=policy.leaseResourcePrefix+join(base,sample.lease),database=join(leases,emergencyLeaseNameV1(resource));writeFileSync(database,`SQLite format 3\0${resource}\0`);rows!.push({pid:950,command:"repo",path:database});}
 const images:ImageDetachPortsV1={
  list:()=>{reads++;return attached===null?undefined:attached.map((name):ImageRowV1=>({image:sample.renumbered===true&&reads%2===0?"/Volumes/stranger.dmg":join(base,name,"fixed.dmg"),devices:sample.deviceless===true?[]:[device(name)],mounts:[]}));},
  run:(_program,args)=>{calls.push(args.join(" "));if(sample.refused===true)return{status:16,message:"Resource busy"};attached=attached!.filter(name=>device(name)!==args.at(-1));return{status:0};},
 };
 const real=emergencyPortsV1(policy,()=>0) as EmergencyPortsV1,ports:RepositoryPartitionsPortsV1={...real,free:()=>2*GIB,open:()=>rows,mounts:()=>[],attachments:()=>attached?.map(name=>join(base,name,"fixed.dmg"))??null,self:[],images};
 return{root,base,calls,images,ports};
};
const planned=(sample:CaseV1)=>Object.entries(sample.bytes??{products:1,nx:1,diagnostics:1,rust:1}).map(([id,bytes])=>({id,bytes}));

test("the python reading plays the same vectors without a mismatch",()=>{
 const run=spawnSync("python3",["-I",join(import.meta.dirname,"..","🐍️.py")],{encoding:"utf8"});
 expect(run.stdout+run.stderr).toBe("");expect(run.status).toBe(0);
});

test("only idle images of partitions that go are detached, never with force, and each outcome is said in both languages",()=>{
 for(const sample of cases){
  const{root,calls,images,ports}=world(sample);
  const done=detachOwnImagesV1({root,policy,ports,images,planned:planned(sample),freeBytes:0,targetBytes:sample.target??1000,nowMs:Date.now(),deadlineMs:sample.late===true?0:Date.now()+60_000});
  expect(done.filter(row=>row.detached).map(row=>row.partition),sample.name).toEqual([...sample.expect]);
  expect(calls.some(call=>call.includes("force")),sample.name).toBe(false);
  if(sample.refused!==true)expect(calls.length,sample.name).toBe(sample.expect.length);
  for(const row of done)expect(ownImageLineV1(row),sample.name).toMatch(row.detached?/was detached .* \/ .*wurde ausgehängt/u:/stays attached\. \S.* \/ .*bleibt eingehängt\. \S/u);
  if(sample.refused===true||sample.renumbered===true||sample.deviceless===true)expect(done[0],sample.name).toMatchObject({partition:"products",detached:false});
 }
});

test("a collection removes what only its own image held, keeps every other image with its bytes, and a dry run detaches nothing",async()=>{
 const signal=new AbortController().signal;
 for(const sample of cases.filter(row=>row.attached!==null&&row.rows!==null&&row.bytes===undefined&&row.late!==true)){
  const{root,base,calls,ports}=world(sample),lines:string[]=[];
  await collectRepositoryPartitionsV1(root,ports,{dryRun:true,signal});expect(calls,sample.name).toEqual([]);
  const done=await collectRepositoryPartitionsV1(root,ports,{dryRun:false,signal,report:line=>lines.push(line)});
  for(const[id,folder]of Object.entries(folders)){
   if(!sample.attached!.includes(folder))continue;
   const gone=sample.expect.includes(id);
   expect(existsSync(join(base,folder)),sample.name+" "+id).toBe(!gone);
   expect(done.items!.some(row=>row.path===id),sample.name+" "+id).toBe(gone);
   expect(lines.some(line=>line.startsWith(`${id}: its own idle disk image was detached`)),sample.name+" "+id).toBe(gone);
   if(!gone)expect(readdirSync(join(base,folder)),sample.name+" "+id).toContain("fixed.dmg");
  }
  for(const name of["l","t"])expect(existsSync(join(base,name,"m","a.bin")),sample.name).toBe(true);
 }
});

test("a collection that needs only the largest partition leaves the images of the others attached",async()=>{
 const{root,base,calls,ports}=world({name:"largest",attached:["p","n","o"],rows:[],expect:["products"]},{p:900_000});
 const done=await collectRepositoryPartitionsV1(root,ports,{dryRun:false,signal:new AbortController().signal,floorBytes:2*GIB+1,targetBytes:2*GIB+500_000});
 expect(calls).toEqual(["detach /dev/disk40"]);expect(done.items!.map(row=>row.path)).toEqual(["products"]);
 for(const name of["n","o"])expect(existsSync(join(base,name,"fixed.dmg"))).toBe(true);
});

test("below the critical floor no process is ended, and what it holds stays with its image and its volume",async()=>{
 const sample:CaseV1={name:"critical",attached:["p"],rows:[{command:"bun",path:"p/m/a.bin"}],expect:[]},{root,base,calls,ports}=world(sample),ended:string[]=[];
 const critical:RepositoryPartitionsPortsV1={...ports,free:()=>1*GIB,table:()=>[{pid:1,parent:0,command:"/sbin/launchd"},{pid:900,parent:1,command:`${base}/t/m/bun/x/bun ${root}/s.ts`}],signal:(pid,name)=>{ended.push(`${name} ${pid}`);return true;},alive:()=>false,umount:device=>{ended.push(`umount ${device}`);return true;}};
 const done=await collectRepositoryPartitionsV1(root,critical,{dryRun:false,signal:new AbortController().signal});
 expect(ended).toEqual([]);expect(calls).toEqual([]);expect(done.keptItems).toContainEqual(expect.objectContaining({path:"products",reason:"partition-held"}));expect(existsSync(join(base,"p","fixed.dmg"))).toBe(true);
});

test("above the hard floor, after the deadline and after a cancel nothing is detached",async()=>{
 const sample=cases[0]!,signal=new AbortController().signal,above=world(sample),late=world(sample),stopped=world(sample),stop=new AbortController();
 await collectRepositoryPartitionsV1(above.root,{...above.ports,free:()=>30*GIB},{dryRun:false,signal});expect(above.calls).toEqual([]);
 await collectRepositoryPartitionsV1(late.root,late.ports,{dryRun:false,signal,deadlineMs:1});expect(late.calls).toEqual([]);expect(existsSync(join(late.base,"p","fixed.dmg"))).toBe(true);
 stop.abort();await expect(collectRepositoryPartitionsV1(stopped.root,stopped.ports,{dryRun:false,signal:stop.signal})).rejects.toThrow();expect(stopped.calls).toEqual([]);
});
