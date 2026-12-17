import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import rows from "./handback.json" with {type:"json"};
import schema from "./handback.schema.json" with {type:"json"};

test("handback vectors follow independent SQLite row custody",()=>{
 expect(new Ajv({strict:true}).validate(schema,rows)).toBe(true);
 const db=new Database(":memory:");
 try{const check=db.query("SELECT ?1=3 AND NOT ?3 AND NOT ?4 AND (NOT ?2 OR ?5) AS waiting");for(const row of rows){const result=check.get(row.state,Number(row.ack),Number(row.guard),Number(row.stage),Number(row.borrowed)) as {waiting:number};expect(Boolean(result.waiting),row.name).toBe(row.expected);}}finally{db.close();}
});
