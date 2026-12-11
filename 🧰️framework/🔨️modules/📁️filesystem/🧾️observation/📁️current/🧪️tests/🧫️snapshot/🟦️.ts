import {afterAll,beforeAll,expect,test} from "bun:test";
import {existsSync,mkdirSync,rmdirSync,mkdtempSync,readdirSync,readFileSync,realpathSync,renameSync,rmSync,statSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {spawnSync} from "node:child_process";
import fixture from "./🔣️.json" with {type:"json"};
import {CurrentPhysicalFilesV1,CurrentPhysicalOwnerV1} from "../../🟦️.ts";
import {PhysicalSnapshotsV1} from "../../🧫️snapshot/🟦️.ts";
import type {FileObservationControlV1} from "../../../🟦️.ts";
import {testPythonV1} from "../../../../../🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";

/** 🧫️ Contract: a file observed under a shared lane root is cloned at observation, so a concurrent writer that replaces or rewrites it before the transfer recheck cannot fail the recheck, the transferred bytes are exactly the observed ones, and a file outside the roots or a custody without snapshots still refuses the rewrite. An independent Python sha256 model validates every claimed digest.
 * @see ./🐍️.py */
const control=():FileObservationControlV1=>({maxBytes:64*1024*1024,maxWork:1_000_000,chunkBytes:4096,cancelled:()=>false,remainingMs:()=>60_000,onProgress:()=>undefined});
const python=testPythonV1();
let root:string;
beforeAll(()=>{root=realpathSync(mkdtempSync(join(tmpdir(),"physical-snapshot-")));});
afterAll(()=>rmSync(root,{recursive:true,force:true}));

const rewrite=(path:string,text:string,mode:string)=>{if(mode==="replace"){const next=`${path}.next`;writeFileSync(next,text);renameSync(next,path);}else writeFileSync(path,text);};
const lane=(name:string)=>{const directory=join(root,name,"lane");mkdirSync(directory,{recursive:true});return directory;};

test("a concurrent rewrite between observation and transfer no longer fails the recheck and the observed bytes are the ones kept",async()=>{
 const model=spawnSync(python!,["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
 expect(model.status,model.stderr).toBe(0);
 const expected=(JSON.parse(model.stdout) as {cases:{original:string;rewritten:string}[]}).cases;
 for(const [index,row] of fixture.cases.entries()){
  const directory=lane(`case-${index}`),snapshots=new PhysicalSnapshotsV1(join(root,`case-${index}`,"n"),[directory]),files=CurrentPhysicalFilesV1.snapshotted(snapshots),owner=new CurrentPhysicalOwnerV1(root,control(),files);
  const path=join(directory,"libfixture.rmeta"),text=join(directory,"fixture.d");writeFileSync(path,row.original);writeFileSync(text,row.original);
  expect((await owner.measure(path))?.sha256,row.label).toBe(expected[index]!.original);
  expect(Buffer.from((await owner.read(text))!).toString(),row.label).toBe(row.original);
  rewrite(path,row.rewritten,row.mode);rewrite(text,row.rewritten,row.mode);
  expect(readFileSync(path,"utf8")).toBe(row.rewritten);
  await files.recheck(control);
  const copy=files.copies.get(path)!;
  expect(readFileSync(copy,"utf8"),row.label).toBe(row.original);
  expect(files.claims.get(path)?.sha256).toBe(expected[index]!.original);
  expect(statSync(copy).ino).not.toBe(statSync(path).ino);
  await snapshots.release();
  expect(existsSync(copy)).toBe(false);expect(existsSync(snapshots.directory)).toBe(false);
 }
});

test("a rewrite outside the snapshot roots, without snapshots, or of the clone itself is still refused",async()=>{
 const directory=lane("refused"),snapshots=new PhysicalSnapshotsV1(join(root,"refused","n"),[directory]);
 const outside=join(root,"refused","outside.rmeta"),inside=join(directory,"inside.rmeta");writeFileSync(outside,"outside");writeFileSync(inside,"inside");
 const covered=CurrentPhysicalFilesV1.snapshotted(snapshots),owner=new CurrentPhysicalOwnerV1(root,control(),covered);
 await owner.measure(outside);await owner.measure(inside);
 writeFileSync(inside,"changed-inside");await covered.recheck(control);
 writeFileSync(outside,"changed-outside");await expect(covered.recheck(control)).rejects.toThrow("before transfer");
 writeFileSync(outside,"outside");await covered.recheck(control);
 writeFileSync(covered.copies.get(inside)!,"tampered");await expect(covered.recheck(control)).rejects.toThrow("before transfer");
 const plain=new CurrentPhysicalFilesV1(),plainOwner=new CurrentPhysicalOwnerV1(root,control(),plain),file=join(directory,"plain.rmeta");writeFileSync(file,"plain");await plainOwner.measure(file);writeFileSync(file,"plain-changed");
 await expect(plain.recheck(control)).rejects.toThrow("before transfer");
 await snapshots.release();
});

test("a subset keeps the clones of its paths even after the original vanished",async()=>{
 const directory=lane("subset"),snapshots=new PhysicalSnapshotsV1(join(root,"subset","n"),[directory]),files=CurrentPhysicalFilesV1.snapshotted(snapshots),owner=new CurrentPhysicalOwnerV1(root,control(),files);
 const path=join(directory,"a.rlib");writeFileSync(path,"a");await owner.measure(path);rmSync(path);
 await files.subset(new Set([path])).recheck(control);
 await snapshots.release();
});

const materialize=(directory:string,names:Record<string,string>)=>{for(const[name,kind]of Object.entries(names)){const path=join(directory,name);if(kind==="directory")mkdirSync(path,{recursive:true});else writeFileSync(path,name);}};
const clear=(directory:string)=>{for(const name of readdirSync(directory)){const path=join(directory,name);if(statSync(path).isDirectory())rmdirSync(path);else rmSync(path);}};

test("a sibling added to a shared lane directory after its roster was observed is benign while a removed or retyped depended-on entry is still refused",async()=>{
 const model=spawnSync(python!,["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
 expect(model.status,model.stderr).toBe(0);
 const expected=(JSON.parse(model.stdout) as {rosters:{benign:boolean}[]}).rosters;
 for(const[index,row]of fixture.rosters.entries()){
  const lanes=lane(`roster-${index}`),directory=join(lanes,"build","wit-bindgen");mkdirSync(directory,{recursive:true});materialize(directory,row.initial);
  const snapshots=new PhysicalSnapshotsV1(join(root,`roster-${index}`,"n"),[lanes]),files=CurrentPhysicalFilesV1.snapshotted(snapshots),owner=new CurrentPhysicalOwnerV1(root,control(),files);
  expect((await owner.directoryEntries(directory))?.length,row.label).toBe(Object.keys(row.initial).length);
  clear(directory);materialize(directory,row.after);
  if(expected[index]!.benign){await owner.recheck();await owner.recheckStructure();}else await expect(owner.recheck(),row.label).rejects.toThrow("roster");
  await snapshots.release();
 }
});

test("outside the shared roots every roster addition is still refused",async()=>{
 const directory=join(lane("roster-plain"),"build");mkdirSync(directory);materialize(directory,{a:"directory"});
 const owner=new CurrentPhysicalOwnerV1(root,control(),new CurrentPhysicalFilesV1());await owner.directoryEntries(directory);
 mkdirSync(join(directory,"b"));await expect(owner.recheck()).rejects.toThrow("roster");
});
