import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import schema from "./🧬️schema/🔣️diagnostic.json" with {type:"json"};
import fixture from "./🔣️diagnostic.json" with {type:"json"};
import {settleMissingSurfaceDiagnosticsV1} from "./🟦️.ts";

test("missing-surface diagnostics retain only the last bounded turn facts",()=>{
 expect(new Ajv().validate(schema,fixture)).toBe(true);
 const turns=Array.from({length:fixture.count},(_,index)=>({uiPatches:[{surface:{instance:1,surface:`window-${index}`}}],effects:[],status:index===fixture.count-1?"idle":"more-work",deferredEvents:fixture.count-index-1,nextWake:null}));
 const db=new Database(":memory:");db.run("CREATE TABLE turns(idx INTEGER, surface TEXT)");for(let index=0;index<fixture.count;index++)db.run("INSERT INTO turns VALUES (?,?)",[index,`1:window-${index}`]);
 const expected=(db.query("SELECT surface FROM turns ORDER BY idx DESC LIMIT ?").all(fixture.tail) as {surface:string}[]).reverse().map(row=>row.surface),actual=settleMissingSurfaceDiagnosticsV1(turns);
 expect(actual.total).toBe(fixture.count);expect(actual.turns.flatMap(row=>row.surfaces)).toEqual(expected);expect(actual.turns.at(-1)?.status).toBe("idle");expect(actual.turns.at(-1)?.deferred).toBe(0);db.close();
});
