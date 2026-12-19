import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {anchorlessStoreV1} from "../♻️retire/🟦️.ts";
import {recordCompilerImageCustodyV1} from "../../📍️layout/🏷️custody.ts";
import {compilerImageCommittedV1,compilerLeftoverPortsV1,retireDeadCompilerBirthV1} from "../♻️retire/💀️birth.ts";
import {compilerImageMountedV1} from "../♻️retire/🩻️image.ts";
import rows from "./dead-birth.json" with {type:"json"};

const declared={filesystemBytes:4096,maximumPhysicalBytes:8192};
const control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:()=>{},yieldContinuation:async()=>{}} as never;

test("the leftover of a dead birth is retired unless an image is mounted, a live holder has it or a finished birth keeps published custody, matching a SQLite model",async()=>{
 const db=new Database(":memory:");
 try{
  db.run("create table leftover(name text,kind text,entries integer,mounted integer,published integer,held integer,committed integer,used integer,detached integer,geometry integer,attachable integer,healthy integer)");
  for(const row of rows){
   const log:string[]=[];
   const geometry=row.geometry??true,attachable=row.attachable??true,healthy=row.healthy??true;
   const ports={kind:()=>row.kind,entries:()=>row.entries,mounted:()=>row.mounted,published:()=>row.published,held:async()=>row.held,geometry:()=>geometry,attach:async()=>attachable,healthy:async()=>healthy,detach:async()=>{log.push("detach");return row.detached;},remove:()=>{log.push("remove");},quarantine:async()=>{log.push("quarantine");return !row.used;}};
   const actual=await retireDeadCompilerBirthV1("/x/target","/x/leases",control,declared,()=>row.committed,ports as never);
   db.query("insert into leftover values(?,?,?,?,?,?,?,?,?,?,?,?)").run(row.name,row.kind,row.entries,Number(row.mounted),Number(row.published),Number(row.held),Number(row.committed),Number(row.used),Number(row.detached),Number(geometry),Number(attachable),Number(healthy));
   const model=db.query(`select case when kind='absent' then 'retired' when kind='other' then 'kept' when entries=0 then 'retired' when (mounted=1 or published=1) and held=1 then 'held' when published=1 and committed=1 and geometry=1 and attachable=1 and healthy=1 then (case when mounted=1 then 'mounted' else 'published' end) when mounted=1 and detached=0 then 'mounted' when used=1 then 'held' else 'retired' end as verdict from leftover where name=?`).get(row.name) as {verdict:string};
   expect(actual,row.name).toBe(row.expected as typeof actual);expect(model.verdict,row.name).toBe(row.expected);
   expect(log,row.name).toEqual(row.action==="none"?[]:row.action.split("+"));
  }
 }finally{db.close();}
});

test("the observations read a real directory",()=>{
 const directory=realpathSync(mkdtempSync(join(tmpdir(),"dead-birth-")));
 try{
  const parent=join(directory,"parent");mkdirSync(parent);
  expect(anchorlessStoreV1(parent)).toBe(false);
  writeFileSync(join(parent,"junk"),"x");expect(anchorlessStoreV1(parent)).toBe(true);
  expect(compilerImageCommittedV1(parent)).toBe(false);
  writeFileSync(join(parent,"image.json"),"{}");expect(anchorlessStoreV1(parent)).toBe(false);expect(compilerImageCommittedV1(parent)).toBe(false);
  writeFileSync(join(parent,"fixed.dmg"),"x");expect(compilerImageCommittedV1(parent)).toBe(true);
  expect(compilerImageMountedV1(parent)).toBe(false);
  mkdirSync(join(parent,"m"));expect(compilerImageMountedV1(parent)).toBe(false);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("a real unheld leftover with an image but no custody rows is quarantined and removed",async()=>{
 const directory=realpathSync(mkdtempSync(join(tmpdir(),"dead-birth-")));
 try{
  const child=join(directory,"child");mkdirSync(child);
  writeFileSync(join(child,"image.json"),"{}");writeFileSync(join(child,"fixed.dmg"),"x");
  const actual=await retireDeadCompilerBirthV1(child,join(directory,"leases"),control,declared);
  expect(actual).toBe("retired");expect(()=>realpathSync(child)).toThrow();expect(()=>realpathSync(child+".orphaned")).toThrow();
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test.skipIf(process.platform!=="darwin")("a real unheld image of a dead birth that is still mounted is detached, quarantined and removed",async()=>{
 const directory=realpathSync(mkdtempSync(join(tmpdir(),"dead-birth-")));
 try{
  const child=join(directory,"child");mkdirSync(child);
  expect(spawnSync("hdiutil",["create","-size","16m","-fs","APFS","-volname","dead",join(child,"fixed.dmg")]).status).toBe(0);
  writeFileSync(join(child,"image.json"),"{}");mkdirSync(join(child,"m"));
  expect(spawnSync("hdiutil",["attach","-nobrowse","-mountpoint",join(child,"m"),join(child,"fixed.dmg")]).status).toBe(0);
  expect(compilerImageMountedV1(child)).toBe(true);
  expect(await retireDeadCompilerBirthV1(child,join(directory,"leases"),control,declared)).toBe("retired");
  expect(()=>realpathSync(child)).toThrow();expect(()=>realpathSync(child+".orphaned")).toThrow();
 }finally{spawnSync("hdiutil",["detach","-force",join(directory,"child","m")]);rmSync(directory,{recursive:true,force:true});}
});

test("a healthy idle published parent keeps its custody after the lease sweep dropped every lease row",async()=>{
 const directory=realpathSync(mkdtempSync(join(tmpdir(),"dead-birth-")));
 try{
  const parent=join(directory,"parent"),leases=join(directory,"leases");mkdirSync(parent);mkdirSync(leases);
  writeFileSync(join(parent,"image.json"),"{}");writeFileSync(join(parent,"fixed.dmg"),"x");
  expect(await retireDeadCompilerBirthV1(parent,leases,control,declared)).toBe("retired");
  mkdirSync(parent);writeFileSync(join(parent,"image.json"),JSON.stringify(declared));writeFileSync(join(parent,"fixed.dmg"),"x");
  const ports={...compilerLeftoverPortsV1(declared),attach:async()=>true,healthy:async()=>true};
  expect(recordCompilerImageCustodyV1(parent)).toBe(true);expect(recordCompilerImageCustodyV1(parent)).toBe(false);
  expect(await retireDeadCompilerBirthV1(parent,leases,control,declared,compilerImageCommittedV1,ports)).toBe("published");
  expect(await retireDeadCompilerBirthV1(parent,leases,control,declared,compilerImageCommittedV1,ports)).toBe("published");
  expect(realpathSync(join(parent,"fixed.dmg"))).toBeTruthy();
 }finally{rmSync(directory,{recursive:true,force:true});}
});
