/** 🫥️ Law: a Rust package that declares no `metadata.semio.cargo-execution` has no Cargo execution; only the refusal that names an absent field says so, and a missing manifest still refuses.
 * @see ../🟨️.mjs */
import {expect,test} from "bun:test";
import {mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {observedFieldV1} from "../../../../👁️observation/🟨️.mjs";
import "../../🦀️native-manifests/🟨️.mjs";
import {fieldAbsentV1} from "../🟨️.mjs";

const pointer="/package/metadata/semio/cargo-execution",manifest=(extra:string)=>`[package]\nname = "sample"\nversion = "0.1.0"\n\n[package.metadata.semio]\nrole = "framework"\n${extra}`;
const read=(path:string)=>{try{return{value:observedFieldV1(path,"toml",pointer)};}catch(error){return{error};}};

test("a package without a cargo-execution declaration is no Cargo execution and not a refusal",()=>{
 const root=mkdtempSync(join(tmpdir(),"cargo-execution-"));
 try{
  const bare=join(root,"bare.toml"),declared=join(root,"declared.toml");
  writeFileSync(bare,manifest(""));writeFileSync(declared,manifest('cargo-execution = "execution.json"\n'));
  const absent=read(bare);
  expect(absent.value).toBeUndefined();expect(fieldAbsentV1(absent.error)).toBe(true);
  expect(read(declared).value).toBe("execution.json");
  const missing=read(join(root,"missing.toml"));
  expect(missing.error).toBeDefined();expect(fieldAbsentV1(missing.error)).toBe(false);
 }finally{rmSync(root,{recursive:true,force:true});}
});
