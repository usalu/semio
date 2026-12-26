/** 🎯️ Contract: an owner whose targets reach overlapping modules gets the facts of one walk per target (every target's modules, the dependencies and files they import), and a module whose content changed is followed again: its new import shows. Cases `./🔣️.json`; the expected facts were also produced by the walk that read every module once per target.
 * @see ../../../🟨️.mjs `discoverBuildOwnerAdmissionFactsV1` */
import {expect,test} from "bun:test";
import {mkdir,mkdtemp,realpath,rm,writeFile} from "node:fs/promises";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {readBuildOwnerRegistryV1,readBuildGraphSelectionV1} from "../../../../../🚪️admission/🟦️.ts";
import fixture from "./🔣️.json";

const producer=await import("../../../../🟨️.mjs"),registry=readBuildOwnerRegistryV1(fixture.registry),selection=readBuildGraphSelectionV1({kind:"tasks",tasks:fixture.targets.map(target=>({project:"app",target}))});

test("targets with overlapping modules keep their facts, and a changed module is followed again",async()=>{
 const root=await realpath(await mkdtemp(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"shared-targets-")));
 const put=async(path:string,bytes:string)=>{await mkdir(dirname(join(root,path)),{recursive:true});await writeFile(join(root,path),bytes);};
 const facts=()=>producer.discoverBuildOwnerAdmissionFactsV1(registry.owners.find(owner=>owner.name==="app")!,fixture.targets,registry,{workspaceRoot:root,selection,nativeCache:new Map(),nativeClosures:new Map()},[]);
 try{
  for(const[path,bytes]of Object.entries(fixture.files))await put(path,bytes);
  const before=await facts();
  expect([...before.dependencies].sort()).toEqual(fixture.expected.dependencies);
  expect([...before.files].filter(file=>file.endsWith(".ts")&&!file.endsWith("📜️script.ts")).sort()).toEqual(fixture.expected.files);
  await put(fixture.change.path,fixture.change.content);
  const after=await facts();
  expect([...after.dependencies].sort()).toEqual(fixture.change.dependencies);
  expect(after.files).toContain(fixture.change.file);
 }finally{await rm(root,{recursive:true,force:true});}
},180000);
