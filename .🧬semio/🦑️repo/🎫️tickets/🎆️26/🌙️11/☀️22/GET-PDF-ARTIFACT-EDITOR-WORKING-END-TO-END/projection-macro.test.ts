import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import fixture from "./projection-macro.json" with {type:"json"};
test("one exported shared-root macro keeps the funded projection contract",()=>{
 const parent=readFileSync(fixture.parent,"utf8"),owner=readFileSync(fixture.owner,"utf8"),db=new Database(":memory:");
 try{
  const count=db.query("select (length(?1)-length(replace(?1,?3,'')) + length(?2)-length(replace(?2,?3,'')))/length(?3) as n").get(parent,owner,fixture.macro);
  expect(count).toEqual({n:1});
  expect(parent).toContain(fixture.declaration);
  const macroOwner=owner.includes(fixture.macro)?owner:parent;
  expect(macroOwner).toContain("#[macro_export]");
  for(const item of fixture.contract)expect(macroOwner).toContain(item);
 }finally{db.close();}
});
