/** 🧪️ Contract: the snapshot carries the root nextest configuration, which every selected Cargo test policy (also of wasm builds run on a snapshot) requires. */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {snapshotEnumerateV1} from "../../🟦️.ts";
import {snapshotInClosureV1} from "../../⏩️advance/🟦️.ts";

test("The root nextest configuration is a snapshot root input, other .config files are not",()=>{
 const root=mkdtempSync(join(tmpdir(),"snapshot-nextest-"));
 try{
  mkdirSync(join(root,".config"),{recursive:true});
  writeFileSync(join(root,".config/nextest.toml"),"[profile.default]\n");
  writeFileSync(join(root,".config/other.toml"),"x=1\n");
  const listed=[...snapshotEnumerateV1(root,[]).keys()];
  expect(listed).toContain(".config/nextest.toml");
  expect(listed).not.toContain(".config/other.toml");
  expect(snapshotInClosureV1(".config/nextest.toml",[])).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});
