import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {READY_STAGES_V1,createReadyPortsV1,type ReadyStageV1} from "../../🟦️.ts";
import {READY_NATIVE_INPUT_RECORD_V1,readyNativeInputRecordV1,readyNativeSourcePathsV1} from "../../🦀️native-source/🟦️.ts";

const modules="🧰️framework/🔨️modules",repo="🧰️framework/🛍️products/🦑️repo";
const fixture=(name:string)=>{
 const root=mkdtempSync(join(tmpdir(),name));
 return {root,write:(path:string,text:string)=>{const file=join(root,...path.split("/"));mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);}};
};
const ports=(root:string,say:(line:string)=>void=()=>{})=>createReadyPortsV1({root,environment:{},origin:"fixture",group:undefined,say});

/** 🦀️ The readiness digest of the stage `repo-mcp` follows the Rust sources and the files the installed release's dep-info names; a schema file no crate reads moves no stage digest.
 * @see ../../🦀️native-source/🧬️schema/🔣️.json */
test("a Rust landing or an embedded data change moves the digest of the native install stage and only that one, an unread schema file moves none",async()=>{
 const {root,write}=fixture("ready-native-source-");
 try{
  write(`${modules}/🏃️process/🦀️.rs`,'const P:&str=include_str!("🧬️schema/🔣️.json");');
  write(`${modules}/🏃️process/🧬️schema/🔣️.json`,"{}");
  write(`${repo}/🔨️modules/⌨️cli/Cargo.toml`,"[package]");
  write(`${repo}/🔨️modules/🧬️schema/🔣️.json`,"{}");
  write("Cargo.lock","lock");
  write(READY_NATIVE_INPUT_RECORD_V1,JSON.stringify(readyNativeInputRecordV1({root,source:"a".repeat(64),sources:[join(root,modules,"🏃️process","🦀️.rs"),join(root,modules,"🏃️process","🧬️schema","🔣️.json"),"/toolchain/lib.rs"]})));
  const seen=await ports(root);
  const changed=async(path:string,text:string)=>{
   const before=await seen.digests();
   write(path,text);
   const after=await seen.digests();
   return after.stages.filter((stage,index)=>stage.digest!==before.stages[index]?.digest).map(stage=>stage.name);
  };
  expect(await changed(`${modules}/🏃️process/🦀️.rs`,'const P:&str=include_str!("🧬️schema/🔣️.json");fn two(){}')).toEqual(["repo-mcp"]);
  expect(await changed("Cargo.lock","lock two")).toEqual(["repo-mcp"]);
  expect(await changed(`${modules}/🏃️process/🧬️schema/🔣️.json`,'{"a":1}')).toEqual(["repo-mcp"]);
  expect(await changed(`${repo}/🔨️modules/🧬️schema/🔣️.json`,'{"a":1}')).toEqual([]);
  expect(await changed(`${modules}/🏃️process/🟦️.ts`,"export {}")).toEqual([]);
  expect(await changed(`${modules}/🏃️process/🧪️tests/🔣️fixture.json`,"{}")).toEqual([]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the Rust source listing is sorted, skips build output, links and data files, and tolerates absent roots",()=>{
 const {root,write}=fixture("ready-native-list-");
 try{
  expect(readyNativeSourcePathsV1(root)).toEqual([]);
  write(`${modules}/b/🦀️.rs`,"");
  write(`${modules}/a/build.rs`,"");
  write(`${modules}/a/target/debug/🦀️.rs`,"");
  write(`${modules}/a/node_modules/x/🦀️.rs`,"");
  write(`${modules}/a/🧬️schema/🔣️.json`,"{}");
  write(`${modules}/a/notes.md`,"");
  write("outside/🦀️.rs","");
  write("Cargo.toml","");
  write(".cargo/config.toml","");
  symlinkSync(join(root,"outside/🦀️.rs"),join(root,modules,"a/link.rs"));
  expect(readyNativeSourcePathsV1(root)).toEqual([".cargo/config.toml","Cargo.toml",`${modules}/a/build.rs`,`${modules}/b/🦀️.rs`]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("only the stage that installs the native command watches the native inputs",()=>{
 expect(READY_STAGES_V1.filter((stage:ReadyStageV1)=>stage.nativeSourceInputs===true).map(stage=>stage.name)).toEqual(["repo-mcp"]);
});

test("without an input record the native inputs are unknown: the Rust sources and their literal embedding targets count, the stage says so in English and German, and a valid record makes them known",async()=>{
 const {root,write}=fixture("ready-native-unknown-");
 try{
  write(`${modules}/🏃️process/🦀️.rs`,'const P:&str=include_str!("🧬️schema/🔣️.json");');
  write(`${modules}/🏃️process/🧬️schema/🔣️.json`,"{}");
  write(`${repo}/🔨️modules/🧬️schema/🔣️.json`,"{}");
  const lines:string[]=[],unknown=await ports(root,line=>{lines.push(line);}),first=(await unknown.digests()).stages.find(stage=>stage.name==="repo-mcp")!.digest;
  expect(lines.some(line=>line.includes("native inputs unknown, building once to learn them")&&line.includes("native Eingaben unbekannt, es wird einmal gebaut, um sie zu lernen"))).toBe(true);
  write(`${repo}/🔨️modules/🧬️schema/🔣️.json`,'{"a":1}');
  expect((await unknown.digests()).stages.find(stage=>stage.name==="repo-mcp")!.digest).toBe(first);
  write(`${modules}/🏃️process/🧬️schema/🔣️.json`,'{"a":1}');
  const embedded=(await unknown.digests()).stages.find(stage=>stage.name==="repo-mcp")!.digest;
  expect(embedded).not.toBe(first);
  write(READY_NATIVE_INPUT_RECORD_V1,JSON.stringify(readyNativeInputRecordV1({root,source:"a".repeat(64),sources:[`${modules}/🏃️process/🦀️.rs`,`${modules}/🏃️process/🧬️schema/🔣️.json`]})));
  const known:string[]=[],learned=await ports(root,line=>{known.push(line);}),second=(await learned.digests()).stages.find(stage=>stage.name==="repo-mcp")!.digest;
  expect(second).not.toBe(embedded);
  expect(known.some(line=>line.includes("native inputs unknown"))).toBe(false);
  write(`${modules}/🏃️process/🧬️schema/🔣️.json`,'{"a":2}');
  expect((await learned.digests()).stages.find(stage=>stage.name==="repo-mcp")!.digest).not.toBe(second);
  write(READY_NATIVE_INPUT_RECORD_V1,"{");
  const invalid:string[]=[];
  await (await ports(root,line=>{invalid.push(line);})).digests();
  expect(invalid.some(line=>line.includes("is invalid")&&line.includes("ist ungültig"))).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});
