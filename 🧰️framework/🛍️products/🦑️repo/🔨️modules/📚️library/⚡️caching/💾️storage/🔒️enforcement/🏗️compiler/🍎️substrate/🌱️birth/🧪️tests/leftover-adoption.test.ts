import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {recordCompilerImageCustodyV1} from "../../📍️layout/🏷️custody.ts";
import {compilerImageCommittedV1,compilerLeftoverAdoptableV1,compilerLeftoverPortsV1,retireDeadCompilerBirthV1} from "../♻️retire/💀️birth.ts";
import {decideCompilerLeftoverV1,observeCompilerLeftoverV1} from "../♻️retire/🪬️adoption.ts";
import {compilerImageHealthyV1,compilerImageMountedV1} from "../♻️retire/🩻️image.ts";
import rows from "./leftover-adoption.json" with {type:"json"};

const here=dirname(fileURLToPath(import.meta.url));
const control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:()=>{},yieldContinuation:async()=>{}} as never;
const bytes=16*1024*1024;

test("the one decision about a leftover matches a SQLite model for every state",()=>{
 const db=new Database(":memory:");
 try{
  db.run("create table leftover(name text,kind text,entries integer,mounted integer,published integer,held integer,committed integer,geometry integer,attachable integer,healthy integer)");
  for(const row of rows)db.query("insert into leftover values(?,?,?,?,?,?,?,?,?,?)").run(row.name,row.kind,row.entries,Number(row.mounted),Number(row.published),Number(row.held),Number(row.committed),Number(row.geometry),Number(row.attachable),Number(row.healthy));
  const model=new Map((db.query("select name,case when kind='absent' then 'absent' when kind='other' then 'keep' when entries=0 then 'empty' when (mounted=1 or published=1) and held=1 then 'held' when published=1 and committed=1 and geometry=1 and attachable=1 and healthy=1 then 'adopt' else 'retire' end as verdict from leftover").all() as {name:string;verdict:string}[]).map(row=>[row.name,row.verdict]));
  for(const row of rows){expect(decideCompilerLeftoverV1(row as never),row.name).toBe(row.expected as never);expect(model.get(row.name),row.name).toBe(row.expected);}
  expect(rows.filter(row=>row.kind==="directory"&&row.entries>0&&row.committed&&row.attachable&&row.healthy).length).toBeGreaterThanOrEqual(16);
 }finally{db.close();}
});

test.skipIf(spawnSync("python3",["--version"]).status!==0)("the Python oracle agrees with every fixture row",()=>{
 const result=spawnSync("python3",["-I",join(here,"leftover-adoption-oracle.py"),join(here,"leftover-adoption.json")],{encoding:"utf8"});
 expect(JSON.parse(result.stdout)).toEqual({rows:rows.length,failures:[]});
 expect(result.status).toBe(0);
});

test("the costly facts are observed only while they can still change the verdict",async()=>{
 const log:string[]=[];
 const make=(over:Record<string,unknown>)=>({kind:()=>"directory",entries:()=>1,mounted:()=>false,published:()=>true,held:async()=>{log.push("held");return false;},geometry:()=>{log.push("geometry");return true;},attach:async()=>{log.push("attach");return true;},healthy:async()=>{log.push("healthy");return true;},...over}) as never;
 await observeCompilerLeftoverV1("/x","/l",control,()=>true,make({published:()=>false}));
 expect(log).toEqual([]);
 await observeCompilerLeftoverV1("/x","/l",control,()=>true,make({geometry:()=>{log.push("geometry");return false;}}));
 expect(log).toEqual(["held","geometry"]);log.length=0;
 await observeCompilerLeftoverV1("/x","/l",control,()=>true,make({mounted:()=>true}));
 expect(log).toEqual(["held","geometry","healthy"]);log.length=0;
 await observeCompilerLeftoverV1("/x","/l",control,()=>true,make({held:async()=>{log.push("held");return true;}}));
 expect(log).toEqual(["held"]);
});

function image(directory:string,mount:boolean,receipt:Record<string,unknown>):void{
 mkdirSync(directory);
 expect(spawnSync("hdiutil",["create","-size","16m","-fs","APFS","-volname","adopt",join(directory,"fixed.dmg")]).status).toBe(0);
 writeFileSync(join(directory,"image.json"),JSON.stringify(receipt));mkdirSync(join(directory,"m"));
 if(mount)expect(spawnSync("hdiutil",["attach","-nobrowse","-mountpoint",join(directory,"m"),join(directory,"fixed.dmg")]).status).toBe(0);
 expect(recordCompilerImageCustodyV1(directory)).toBe(true);
}

test.skipIf(process.platform!=="darwin")("a real mounted, published, idle image of the declared geometry is adopted and stays mounted",async()=>{
 const directory=realpathSync(mkdtempSync(join(tmpdir(),"adopt-"))),declared={filesystemBytes:bytes,maximumPhysicalBytes:2*bytes},leases=join(directory,"leases"),child=join(directory,"child");
 try{
  mkdirSync(leases);image(child,true,declared);
  expect(compilerImageMountedV1(child)).toBe(true);
  expect(await compilerImageHealthyV1(child,control)).toBe(true);
  expect(await compilerLeftoverAdoptableV1(child,leases,control,declared)).toBe(true);
  expect(await retireDeadCompilerBirthV1(child,leases,control,declared)).toBe("mounted");
  expect(compilerImageMountedV1(child)).toBe(true);
  expect(compilerImageCommittedV1(child)).toBe(true);
  expect(await compilerLeftoverAdoptableV1(child,leases,control,{...declared,filesystemBytes:2*bytes})).toBe(false);
  expect(await retireDeadCompilerBirthV1(child,leases,control,{...declared,filesystemBytes:2*bytes})).toBe("retired");
  expect(()=>realpathSync(child)).toThrow();
 }finally{spawnSync("hdiutil",["detach","-force",join(directory,"child","m")]);rmSync(directory,{recursive:true,force:true});}
});

test.skipIf(process.platform!=="darwin")("a real unmounted, published, idle image of the declared geometry is attached and adopted",async()=>{
 const directory=realpathSync(mkdtempSync(join(tmpdir(),"adopt-"))),declared={filesystemBytes:bytes,maximumPhysicalBytes:2*bytes},leases=join(directory,"leases"),child=join(directory,"child");
 try{
  mkdirSync(leases);image(child,false,declared);
  expect(compilerImageMountedV1(child)).toBe(false);
  expect(await compilerLeftoverAdoptableV1(child,leases,control,declared)).toBe(true);
  expect(compilerImageMountedV1(child)).toBe(true);
  expect(await compilerLeftoverAdoptableV1(child,leases,control,declared,compilerImageCommittedV1,{...compilerLeftoverPortsV1(declared),healthy:async()=>false})).toBe(false);
  expect(await retireDeadCompilerBirthV1(child,leases,control,declared,compilerImageCommittedV1,{...compilerLeftoverPortsV1(declared),healthy:async()=>false})).toBe("retired");
  expect(()=>realpathSync(child)).toThrow();
 }finally{spawnSync("hdiutil",["detach","-force",join(directory,"child","m")]);rmSync(directory,{recursive:true,force:true});}
});
