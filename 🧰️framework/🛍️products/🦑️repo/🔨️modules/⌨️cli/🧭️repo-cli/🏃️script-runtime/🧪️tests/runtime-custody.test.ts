import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./runtime-custody.json" with {type:"json"};
import schema from "./runtime-custody.schema.json" with {type:"json"};

test("runtime custody cases agree with the independent SQLite path oracle",()=>{
 expect(new Ajv({strict:false}).validate(schema,fixture)).toBe(true);
 const db=new Database(":memory:");try{for(const row of fixture.cases){const result=db.query(`select case when ?1 not like '/work/m/%' then 'use' when ?1 <> ?2||'/bun' or ?3 like '/work/m/%' or ?3='/work/m' then 'refuse' else 'adopt' end action`).get(row.selected,row.tools,row.user) as {action:string};expect(result.action,row.id).toBe(row.action);}}finally{db.close();}
});
