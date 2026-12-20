import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

test("diagnostic text fixtures have the same UTF-8 bytes as SQLite",()=>{
 expect(new Ajv().validate(schema,fixture)).toBe(true);
 const db=new Database(":memory:");try{for(const row of fixture.cases){const oracle=db.query("select hex(cast(? as blob)) bytes").get(row.text) as {bytes:string};expect(Buffer.from(row.expected).toString("hex").toUpperCase()).toBe(oracle.bytes);expect(row.body).toBeGreaterThan(0);}}finally{db.close();}
});
