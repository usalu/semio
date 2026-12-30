import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv2020 from "ajv/dist/2020";
import fixture from "./atomic-inspection.json";
import schema from "./atomic-inspection.schema.json";

test("atomic group neutral vectors agree with SQLite identity and uniqueness laws",()=>{
 expect(new Ajv2020().compile(schema)(fixture)).toBe(true);using db=new Database(":memory:");
 const sql=`SELECT COUNT(*)>0 AND COUNT(DISTINCT json_extract(value, '$.id'))=COUNT(*) AND MIN(length(json_extract(value, '$.id'))>0 AND json_extract(value, '$.document')=? AND json_extract(value, '$.actor')=? AND json_extract(value, '$.actor')<>'' AND json_extract(value, '$.transaction')=? AND json_extract(value, '$.transaction')<>'' AND json_extract(value, '$.tool')=? AND length(json_extract(value, '$.tool'))>15 AND substr(json_extract(value, '$.tool'),-15)='#original-media') AS valid FROM json_each(?)`;
 const query=db.query(sql);for(const sample of fixture.cases){const first=sample.rows[0];const actual=(query.get(fixture.document,fixture.actor,first?.transaction??"",first?.tool??"",JSON.stringify(sample.rows)) as {valid:number}).valid===1;expect(actual,sample.id).toBe(sample.expected);}
});
