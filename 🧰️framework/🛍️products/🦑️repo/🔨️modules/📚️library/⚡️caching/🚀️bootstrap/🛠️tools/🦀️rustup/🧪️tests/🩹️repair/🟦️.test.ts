/** 🩹️ Contract: a damaged Rustup toolchain (missing manifest, unreadable compiler, gone component) is recognised by the closed markers of the schema and removed, together with its update hash, so the next install provisions it from scratch; a complete toolchain, an absent one and every other fault stay untouched. The vectors are language-agnostic and a Python oracle plays them against the same schema.
 * @see ../../📥️installation/🩹️repair/🟦️.ts
 * @see ./🐍️.py */
import {afterEach,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {repairRustupToolchainV1,rustupToolchainBrokenV1} from "../../📥️installation/🩹️repair/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import vectors from "./🔣️.json" with {type:"json"};

const protocol=schema.definitions.Protocol.const,scratch:string[]=[];
afterEach(()=>{for(const path of scratch.splice(0))rmSync(path,{recursive:true,force:true});});

test("the markers and the policy of the schema play the shared vectors",()=>{
 for(const row of vectors.markers)expect(rustupToolchainBrokenV1(row.output,protocol.brokenToolchainMarkers),row.name).toBe(row.expect);
 expect({toolchainManifest:protocol.toolchainManifest,updateHashDirectory:protocol.updateHashDirectory,markerCount:protocol.brokenToolchainMarkers.length}).toEqual(vectors.protocol);
});

test("the python oracle plays the same vectors without a mismatch",()=>{
 const run=spawnSync("python3",["-I",join(import.meta.dirname,"🐍️.py")],{encoding:"utf8"});
 expect(run.stdout).toBe("");expect(run.status).toBe(0);
});

test("a damaged toolchain generation is removed with its update hash, a complete or absent one is not, and a second call changes nothing",async()=>{
 for(const row of vectors.repairs){
  const home=mkdtempSync(join(tmpdir(),"rustup-repair-"));scratch.push(home);
  const toolchain="nightly-2026-07-20-aarch64-apple-darwin",directory=join(home,"toolchains",toolchain),hash=join(home,protocol.updateHashDirectory,toolchain);
  if(row.directory){mkdirSync(join(directory,"bin"),{recursive:true});writeFileSync(join(directory,"bin","rustc"),"x");}
  if(row.manifest){mkdirSync(join(directory,...protocol.toolchainManifest.slice(0,-1)),{recursive:true});writeFileSync(join(directory,...protocol.toolchainManifest),"m");}
  mkdirSync(join(home,protocol.updateHashDirectory),{recursive:true});writeFileSync(hash,"h");
  expect(await repairRustupToolchainV1(directory,home,toolchain,protocol.toolchainManifest,protocol.updateHashDirectory,row.force),row.name).toBe(row.expect);
  expect(existsSync(directory),row.name).toBe(row.directory&&!row.expect);
  expect(existsSync(hash),row.name).toBe(!row.expect);
  expect(await repairRustupToolchainV1(directory,home,toolchain,protocol.toolchainManifest,protocol.updateHashDirectory,row.force),row.name+" again").toBe(false);
 }
});
