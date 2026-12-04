import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./export.json";
test("history birth reaches its public facade",async()=>{
 const body=await Bun.file(new URL("../🦀️.rs",import.meta.url)).text(),decoder=await Bun.file(new URL("../../🦀️.rs",import.meta.url)).text(),history=await Bun.file(new URL("../../../../🦀️.rs",import.meta.url)).text();
 const db=new Database(":memory:");try{const query=db.query("SELECT instr(?1,?2)>0 AS found");for(const [source,part] of [[body,`pub struct ${fixture.name}`],[decoder,`#[path=\"${fixture.path}\"]`],[decoder,`mod ${fixture.module};`],[decoder,`pub use ${fixture.module}::${fixture.name};`],[history,fixture.name]])expect(query.get(source,part)).toEqual({found:1});expect(query.get(decoder.replace(`pub use ${fixture.module}::${fixture.name};`,""),`pub use ${fixture.module}::${fixture.name};`)).toEqual({found:0});}finally{db.close();}
 expect(history).toContain(`pub use ${fixture.parent}::{`);
});
