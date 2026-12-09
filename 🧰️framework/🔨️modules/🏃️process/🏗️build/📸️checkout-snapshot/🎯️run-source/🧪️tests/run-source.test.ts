import {expect,test} from "bun:test";
import {mkdtempSync,mkdirSync,readFileSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join,resolve} from "node:path";
import {captureCheckoutSnapshotV1,requireCheckoutSnapshotRootV1,verifyCheckoutSnapshotV1} from "../../🟦️.ts";
import {holdRunSourceV1,runSourceCargoV1,runSourceEnvironmentV1,runSourceOfEnvironmentV1,runSourcePathV1,RUN_SOURCE_ENVIRONMENT_V1} from "../🟦️.ts";
import laws from "./run-source.json" with {type:"json"};

const scratch=()=>realpathSync(mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"rs-")));

test("run source paths and environment follow the language-neutral laws",()=>{
 expect(RUN_SOURCE_ENVIRONMENT_V1).toBe(laws.environmentVariable);
 const live=resolve("/tmp/semio-live"),root=join(live,"..","c","0123456789abcdef"),source=Object.freeze({root:resolve(root),origin:live,digest:laws.digest});
 for(const row of laws.paths){
  const mapped=runSourcePathV1(source,resolve(live,row.live));
  expect(mapped).toBe(row.outside?resolve(live,row.live):resolve(source.root,row.snapshot));
 }
 const control=Object.freeze({});
 const cargo=runSourceCargoV1(source,control);
 expect(cargo.sourceRoot).toBe(source.root);
 expect(cargo.liveSourceOrigin.workspace).toBe(live);
 expect(cargo.liveSourceOrigin.control).toBe(control);
 expect(Object.isFrozen(cargo)&&Object.isFrozen(cargo.liveSourceOrigin)).toBe(true);
 const environment=runSourceEnvironmentV1(source);
 expect(Object.keys(environment)).toEqual([laws.environmentVariable]);
 expect(JSON.parse(environment[laws.environmentVariable]!)).toEqual({root:source.root,origin:live,digest:laws.digest});
 expect(runSourceOfEnvironmentV1({},live)).toBeUndefined();
 expect(runSourceOfEnvironmentV1(environment,resolve("/tmp/other-live"))).toBeUndefined();
});

test("run source environments that are not exactly a managed checkout of the workspace are refused",()=>{
 const live=resolve("/tmp/semio-live");
 for(const row of laws.refusals){
  const text=typeof row.value==="string"?row.value:JSON.stringify(row.value).replaceAll("{origin}",live);
  expect(()=>runSourceOfEnvironmentV1({[laws.environmentVariable]:text},live),row.id).toThrow();
 }
});

test("a live edit during a build neither changes nor invalidates the held run source",async()=>{
 const base=scratch(),live=join(base,"live"),state=join(base,"state"),environment={SEMIO_LAND_CACHE:join(base,"base"),SEMIO_LANGUAGE:"en"};
 try{
  mkdirSync(live);mkdirSync(state);mkdirSync(join(live,"crate"));
  writeFileSync(join(live,"crate","lib.rs"),"pub fn one()->u8{1}\n");writeFileSync(join(live,"Cargo.toml"),"[workspace]\n");
  const snapshot=await captureCheckoutSnapshotV1({workspace:live,state,environment,entries:["crate","Cargo.toml"],readOnly:false,retention:{minimumFreeBytes:0}});
  const source=await holdRunSourceV1(snapshot.root,live,environment);
  expect(source).toEqual({root:snapshot.root,origin:live,digest:snapshot.digest});
  const manifest=runSourcePathV1(source,join(live,"Cargo.toml")),compiled=runSourcePathV1(source,join(live,"crate","lib.rs"));
  expect(manifest.startsWith(source.root)).toBe(true);
  const build=async()=>{
   writeFileSync(join(live,"crate","lib.rs"),"pub fn one()->u8{2}\n");
   writeFileSync(join(live,"crate","added.rs"),"pub fn added(){}\n");
   rmSync(join(live,"Cargo.toml"));
   return readFileSync(compiled,"utf8");
  };
  expect(await build()).toBe("pub fn one()->u8{1}\n");
  expect((await requireCheckoutSnapshotRootV1(source.root,live,environment)).digest).toBe(source.digest);
  const verified=await verifyCheckoutSnapshotV1(source.root,{strictLinks:true});
  expect(verified.ok).toBe(true);
  expect(verified.digest).toBe(source.digest);
  expect(readFileSync(manifest,"utf8")).toBe("[workspace]\n");
  await expect(holdRunSourceV1(live,live,environment)).rejects.toThrow();
 }finally{rmSync(base,{recursive:true,force:true});}
},30000);
