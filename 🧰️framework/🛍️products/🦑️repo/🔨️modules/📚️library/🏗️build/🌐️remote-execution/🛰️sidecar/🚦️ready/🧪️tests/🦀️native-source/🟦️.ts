import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {READY_STAGES_V1,createReadyPortsV1,type ReadyStageV1} from "../../🟦️.ts";
import {readyNativeSourcePathsV1} from "../../🦀️native-source/🟦️.ts";

const modules="🧰️framework/🔨️modules",repo="🧰️framework/🛍️products/🦑️repo";

/** 🦀️ The readiness digest of the stage `repo-mcp` follows the Rust sources of the native command and no other stage digest moves with them. */
test("a Rust landing moves the digest of the native install stage and only that one",async()=>{
 const root=mkdtempSync(join(tmpdir(),"ready-native-source-"));
 try{
  const write=(path:string,text:string)=>{const file=join(root,path);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);};
  write(`${modules}/🏃️process/🦀️.rs`,"fn one(){}");
  write(`${repo}/🔨️modules/⌨️cli/Cargo.toml`,"[package]");
  write(`${repo}/🔨️modules/🧬️schema/🔣️.json`,"{}");
  write("Cargo.lock","lock");
  const ports=await createReadyPortsV1({root,environment:{},origin:"fixture",group:undefined,say:()=>{}});
  const changed=async(path:string,text:string)=>{
   const before=await ports.digests();
   write(path,text);
   const after=await ports.digests();
   return after.stages.filter((stage,index)=>stage.digest!==before.stages[index]?.digest).map(stage=>stage.name);
  };
  expect(await changed(`${modules}/🏃️process/🦀️.rs`,"fn two(){}")).toEqual(["repo-mcp"]);
  expect(await changed("Cargo.lock","lock two")).toEqual(["repo-mcp"]);
  expect(await changed(`${repo}/🔨️modules/🧬️schema/🔣️.json`,'{"a":1}')).toEqual(["repo-mcp"]);
  expect(await changed(`${modules}/🏃️process/🟦️.ts`,"export {}")).toEqual([]);
  expect(await changed(`${modules}/🏃️process/🧪️tests/🔣️fixture.json`,"{}")).toEqual([]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the native source listing is sorted, skips build output and links, and tolerates absent roots",()=>{
 const root=mkdtempSync(join(tmpdir(),"ready-native-list-"));
 try{
  expect(readyNativeSourcePathsV1(root)).toEqual([]);
  const write=(path:string,text:string)=>{const file=join(root,path);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);};
  write(`${modules}/b/🦀️.rs`,"");
  write(`${modules}/a/build.rs`,"");
  write(`${modules}/a/target/debug/🦀️.rs`,"");
  write(`${modules}/a/node_modules/x/🦀️.rs`,"");
  write(`${modules}/a/🧬️schema/🔣️.json`,"{}");
  write(`${modules}/a/notes.md`,"");
  write("outside/🦀️.rs","");
  write("Cargo.toml","");
  symlinkSync(join(root,"outside/🦀️.rs"),join(root,modules,"a/link.rs"));
  expect(readyNativeSourcePathsV1(root)).toEqual([`${modules}/a/build.rs`,`${modules}/a/🧬️schema/🔣️.json`,`${modules}/b/🦀️.rs`,"Cargo.toml"].sort());
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("only the stage that installs the native command watches the Rust sources",()=>{
 expect(READY_STAGES_V1.filter((stage:ReadyStageV1)=>stage.nativeSourceInputs===true).map(stage=>stage.name)).toEqual(["repo-mcp"]);
});

test("a data file a Rust source embeds is a native input wherever it lives, so a contract policy change moves the digest of the native install stage",async()=>{
 const root=mkdtempSync(join(tmpdir(),"ready-native-embed-"));
 try{
  const write=(path:string,text:string)=>{const file=join(root,path);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);};
  write(`${repo}/🔨️modules/📚️library/🧾️ledger/🔣️policy.json`,'{"x-contract":1}');
  write(`${repo}/🔨️modules/📚️library/🧾️ledger/📜️contract/🦀️.rs`,'const POLICY:&str=include_str!("../🔣️policy.json");const B:&[u8]=include_bytes!("../blob.bin");const GONE:&str=include_str!("../missing.json");const UP:&str=include_str!("../../../../../../../../../../outside.json");');
  write(`${repo}/🔨️modules/📚️library/🧾️ledger/blob.bin`,"b");
  write(`${repo}/🔨️modules/📚️library/🧾️ledger/notes.json`,"{}");
  write("outside.json","{}");
  expect(readyNativeSourcePathsV1(root)).toEqual([`${repo}/🔨️modules/📚️library/🧾️ledger/blob.bin`,`${repo}/🔨️modules/📚️library/🧾️ledger/📜️contract/🦀️.rs`,`${repo}/🔨️modules/📚️library/🧾️ledger/🔣️policy.json`].sort());
  const ports=await createReadyPortsV1({root,environment:{},origin:"fixture",group:undefined,say:()=>{}});
  const before=await ports.digests();
  write(`${repo}/🔨️modules/📚️library/🧾️ledger/🔣️policy.json`,'{"x-contract":2}');
  const after=await ports.digests();
  expect(after.stages.filter((stage,index)=>stage.digest!==before.stages[index]?.digest).map(stage=>stage.name)).toEqual(["repo-mcp"]);
  const independent=spawnSync("python3",["-I","-c","import re,sys,os\nroot,src=sys.argv[1:3]\ntext=open(os.path.join(root,src)).read()\nprint(sorted(os.path.normpath(os.path.join(os.path.dirname(src),m)) for m in re.findall(r'include_(?:str|bytes)!\\s*\\(\\s*\"([^\"\\\\]+)\"',text) if os.path.isfile(os.path.join(root,os.path.normpath(os.path.join(os.path.dirname(src),m))))))",root,`${repo}/🔨️modules/📚️library/🧾️ledger/📜️contract/🦀️.rs`],{encoding:"utf8"});
  expect(independent.stdout,independent.stderr).toContain("🔣️policy.json");expect(independent.stdout).toContain("blob.bin");expect(independent.stdout).not.toContain("missing.json");
 }finally{rmSync(root,{recursive:true,force:true});}
});
