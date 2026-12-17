import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {Database} from "bun:sqlite";

test("the native Go suite owner exposes the three projection fields",()=>{
 const file=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧩️units/🐹️go/🪆️overlay/🦀️.rs");
 const source=readFileSync(file,"utf8"),db=new Database(":memory:");
 try{
  for(const name of ["pub struct Suite","pub fn suite(","pub packages:","pub source_replacements:","pub test_replacements:"]){
   const witness=db.query("select instr(?,?) > 0 as present").get(source,name) as {present:number};
   expect(witness.present,name).toBe(1);
  }
 }finally{db.close();}
});
