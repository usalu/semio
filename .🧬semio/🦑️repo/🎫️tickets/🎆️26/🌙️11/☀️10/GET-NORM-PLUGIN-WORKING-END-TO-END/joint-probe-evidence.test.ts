import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import schema from "./joint-probe-evidence.schema.json" with {type:"json"};
import fixture from "./joint-probe-evidence.fixture.json" with {type:"json"};
import {jointProbeFailureV1} from "./joint-probe-evidence.mjs";

test("joint failure evidence retains bounded ordered browser failures",()=>{
 expect(new Ajv().validate(schema,fixture)).toBe(true);
 const requests=Array.from({length:fixture.count},(_,index)=>`request-${index}`),db=new Database(":memory:");
 db.run("CREATE TABLE requests(idx INTEGER,value TEXT)");requests.forEach((value,index)=>db.run("INSERT INTO requests VALUES (?,?)",[index,value]));
 const expected=(db.query("SELECT value FROM requests ORDER BY idx LIMIT ?").all(fixture.limit) as {value:string}[]).map(row=>row.value);
 const evidence=jointProbeFailureV1({error:"x".repeat(2000),url:"/test",body:"y".repeat(2000),faults:requests,requests});
 expect(evidence.failedRequests).toEqual(expected);expect(evidence.faults).toEqual(expected);expect(evidence.error.length).toBe(1000);expect(evidence.body.length).toBe(1000);db.close();
});
