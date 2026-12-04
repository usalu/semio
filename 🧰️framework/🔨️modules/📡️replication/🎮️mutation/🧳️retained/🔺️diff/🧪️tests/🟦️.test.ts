import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import law from "./🧫️fixtures/🛑️start.json";
test("diff close starts the selected owner only after its flag grant",()=>{const db=new Database(":memory:");try{const q=db.query("SELECT CASE WHEN ?=0 OR ?=0 THEN CASE WHEN ?>=? AND ?>0 THEN 1 ELSE 0 END ELSE 0 END AS work");for(const row of law.cases){const result=q.get(Number(row.parent),Number(row.child),row.grant,law.flagBytes,row.maximumWork) as {work:number};expect(result.work).toBe(row.work);expect(result.work*law.flagBytes).toBe(row.copy);expect(row.parent||(!row.parent&&result.work===1)).toBe(row.nextParent);expect(row.child||(row.parent&&!row.child&&result.work===1)).toBe(row.nextChild)}}finally{db.close()}});


test("the paid handback entry belongs to the central owning cursor",async()=>{
 const fixture=await Bun.file(new URL("./🧫️fixtures/handback-owner.json",import.meta.url)).json(),source=await Bun.file(new URL("../🦀️.rs",import.meta.url)).text();
 const schema=await Bun.file(new URL("./🧫️fixtures/handback-owner.schema.json",import.meta.url)).json(),validate=new Ajv().compile(schema);expect(validate(fixture),JSON.stringify(validate.errors)).toBe(true);
 const trait=source.indexOf(fixture.trait),owner=source.indexOf(fixture.owner),method=source.indexOf(fixture.method),reply=source.indexOf("fn commit_reply",owner);
 const db=new Database(":memory:"),row=db.query("SELECT ? > ? AND ? > ? AND ? < ? AS owned").get(owner,trait,method,owner,method,reply) as {owned:number};
 expect(Boolean(row.owned)).toBe(fixture.expectedOwner);expect(source.slice(method,reply)).toContain("self.commit_reply(diff,original,post,handback,loan,body,maximum_work_units,effect,reply,recover)");db.close();
});
