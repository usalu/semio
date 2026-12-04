import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import fixture from "./🔣️.json" with {type:"json"};

const read=(path:string)=>readFileSync(new URL(path,import.meta.url),"utf8");
test("persisted tagged macros resolve each public store source through the operation-wire owner",()=>{
 const facade=read("../../🦀️.rs"),kernel=read("../../../../📦️packages/🦀️rust/🦀️.rs"),wire=read("../../🎮️one-item/📬️publication/📥️lifted/🧵️operation-wire/🦀️.rs"),receiving=read("../../🎮️one-item/📬️publication/📥️lifted/🧵️operation-wire/🧳️receiving/🦀️.rs"),db=new Database(":memory:");
 try{
  const line=facade.split("\n").find(row=>row.startsWith("pub use prepared_operation_wire::{"));expect(line).toBeDefined();
  for(const row of fixture){const macro=kernel.split("macro_rules! "+row.macro+" {")[1]?.split("\n#[macro_export]")[0];expect(macro).toContain("$crate::os_store::"+row.name);expect(line).toContain(row.name);expect(wire).toContain(row.name);expect(receiving).toContain("pub fn "+row.name);const result=db.query("select instr(?1, ?2) > 0 present").get(line,row.name);expect(result).toEqual({present:1});}
 }finally{db.close();}
});
