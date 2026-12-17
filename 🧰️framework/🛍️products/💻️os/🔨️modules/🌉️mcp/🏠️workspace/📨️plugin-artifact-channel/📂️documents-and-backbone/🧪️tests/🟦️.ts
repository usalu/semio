import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import rows from "./archive-trace.json";

test("archive diagnostics accept only a bounded numeric ownership record",()=>{
 const db=new Database(":memory:");
 try{for(const row of rows){const match=/^SEMIO_ARCHIVE_DIAG ([0-9]+) ([0-9]+) ([0-9]+) ([0-9]+) ([0-9]+) ([0-9]+) ([0-9]+) ([0-9]+) ([0-9]+)$/.exec(row.line);const v=match?.slice(1).map(Number);const accepted=!!v&&v[0]!<=4&&v[1]!<=10&&(v[2]!<=4||v[2]===255)&&v.slice(3,6).every(n=>n<=1)&&(v[6]!<=11||v[6]===255)&&v.slice(7).every(n=>n<=1);expect(db.query("SELECT ? AS accepted").get(Number(accepted))).toEqual({accepted:Number(row.accepted)});}}finally{db.close()}
});
