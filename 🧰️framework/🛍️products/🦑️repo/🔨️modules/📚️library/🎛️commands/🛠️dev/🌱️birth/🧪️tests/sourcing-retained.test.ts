import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./sourcing-retained.json" with {type:"json"};
import {rootDevPlaygroundRequestV1} from "../📨️playground-request/🟦️.ts";
test("Sourcing admits only exact React prototype bare and digest cuts",()=>{
 const validate=new Ajv({strict:false}).compile(schema.$defs.PlaygroundRequest),db=new Database(":memory:");
 try{for(const row of fixture.cases){const oracle=Boolean(db.query("select ?1 in (\"bare\",\"digest\")").values(row.id)[0]![0]);expect(oracle).toBe(row.accepted);expect(Boolean(validate(row.request)),row.id).toBe(oracle);const actual=rootDevPlaygroundRequestV1(["dev","playground",...row.args]);expect(Boolean(actual),row.id).toBe(oracle);if(actual)expect(actual).toEqual(row.request);}}finally{db.close();}
});
