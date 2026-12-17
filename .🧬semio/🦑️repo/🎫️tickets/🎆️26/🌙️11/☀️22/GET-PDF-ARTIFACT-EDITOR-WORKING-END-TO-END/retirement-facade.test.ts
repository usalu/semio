import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {Database} from "bun:sqlite";

test("the job context uses its existing native decoder facade",()=>{
 const root="🧰️framework/🔨️modules/🧵️job/⏱️context";
 const source=readFileSync(resolve(root,"🦀️.rs"),"utf8"),manifest=readFileSync(resolve(root,"🧱️step/📦️packages/🦀️rust/Cargo.toml"),"utf8");
 const db=new Database(":memory:");
 try{
  expect(db.query("select instr(?,?) > 0 as ok").get(source,"semio_framework_value_native_owned::native_decoding::NativeRetirementDecodeControl")).toEqual({ok:1});
  expect(db.query("select instr(?,?) > 0 as ok").get(manifest,"semio-framework-value-native-owned = { workspace = true }")).toEqual({ok:1});
 }finally{db.close();}
});
