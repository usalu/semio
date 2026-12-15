import {test,expect} from "bun:test";
import {mkdtempSync,mkdirSync,writeFileSync,readFileSync,rmSync} from "node:fs";
import {join} from "node:path";
import {buildCargoArtifacts} from "../../🟦️.ts";
import {publishedCargoArtifactDirectoryV1} from "../../📤️published/🟦️.ts";
import {captureOwnedCommandV1} from "../../../../🎛️owned-execution/🟦️.ts";
import {requestedCompilerAdmissionControlV1} from "../../../../🏗️build/🎟️capacity/🟦️.ts";
import {withIssuedLawStorageV1,lawBuildOptionsV1,lawCompilerConfigurationV1} from "../../🧪️tests/🦀️cargo/🟦️.ts";
import {withBuildTestInvocationV1} from "../../../../🧪️testing/📥️invocation/🟦️.ts";
import {scriptInvocationEnvironment} from "../../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import {privateRepositoryWorkspaceV1} from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🧫️private-repository/🟦️.ts";

test("final-only no LTO links and reuses release dependencies",async()=>{
 const repository=await privateRepositoryWorkspaceV1();
 await withBuildTestInvocationV1(original=>withIssuedLawStorageV1(original,new AbortController().signal,async(law,admission)=>{
  const control=requestedCompilerAdmissionControlV1(admission,180000),root=mkdtempSync(join(law.root,"hf-")),manifest=join(root,"Cargo.toml"),leaseDirectory=(mkdirSync(join(root,"l")),join(root,"l")),policy={version:1 as const,mode:"release" as const,cwd:root,compilerConfiguration:lawCompilerConfigurationV1(root),buildDirectory:join(root,"b"),captureDirectory:join(root,"c"),leaseDirectory,budgetMs:180000},environment=scriptInvocationEnvironment(original,{...process.env,...law.environment,SEMIO_TEST_ARTIFACT_DIR:undefined});
  try {
   mkdirSync(join(root,"dep"));
   writeFileSync(manifest,'[workspace]\n[package]\nname="hf"\nversion="0.0.0"\nedition="2021"\n[dependencies]\ndep={path="dep"}\n[[bin]]\nname="hf"\npath="main.rs"\n');
   writeFileSync(join(root,"dep/Cargo.toml"),'[package]\nname="dep"\nversion="0.0.0"\nedition="2021"\n[lib]\npath="lib.rs"\n');
   writeFileSync(join(root,"Cargo.lock"),'version=4\n[[package]]\nname="dep"\nversion="0.0.0"\n[[package]]\nname="hf"\nversion="0.0.0"\ndependencies=["dep"]\n');
   writeFileSync(join(root,"dep/lib.rs"),"pub fn value()->u32{42}\n");writeFileSync(join(root,"main.rs"),'fn main(){println!("{}",dep::value());}\n');
   const run=async(command:"build"|"rustc",args:string[])=>{let receipt="";await buildCargoArtifacts(manifest,args,policy,lawBuildOptionsV1(law,control,{command,environment,provenance:path=>{receipt=path;}}));return JSON.parse(readFileSync(receipt,"utf8")).units.map((unit:any)=>unit.message);};
   const first=await run("build",["--bin","hf"]);expect(first.find((unit:any)=>unit.target.name==="dep").fresh).toBe(false);
   const second=await run("rustc",["--bin","hf","--","-C","lto=off"]);expect(second.find((unit:any)=>unit.target.name==="dep").fresh).toBe(true);
   const binary=join(publishedCargoArtifactDirectoryV1(law.storage.backing.root,manifest,"release"),process.platform==="win32"?"hf.exe":"hf");expect(await captureOwnedCommandV1(binary,[],root,{control,env:environment})).toBe("42\n");
  }finally{rmSync(root,{recursive:true,force:true});}
 }));
},240000);
