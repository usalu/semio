import {expect,test} from 'bun:test';
import {Database} from 'bun:sqlite';
import Ajv from 'ajv/dist/2020';
import schema from './name-authority.schema.json';
import fixture from './name-authority-cases.json';

test('neutral selected Name route contract agrees with schema and SQLite',()=>{
 const validate=new Ajv({strict:true}).compile(schema),db=new Database(':memory:');
 try { for(const row of fixture.cases){
  const valid=validate(row.command);
  const value=row.command as {entityId?:string;expectedRevision?:string;instanceId?:number;windowId?:string;nameParts?:string[]};
  db.exec('CREATE TEMP TABLE IF NOT EXISTS roster(id TEXT); DELETE FROM roster');for(const id of row.roster)db.query('INSERT INTO roster VALUES (?)').run(id);
  const result=db.query("SELECT ?1 = ?2 AND ?3 = ?4 AND (SELECT COUNT(*) FROM roster WHERE id = ?5) = 1 AND ?6 = 1 AND ?7 <> 'raw-replacement' AND ?8 = 'ifc-inspector-1' AND (SELECT COALESCE(SUM(length(value)),0) FROM json_each(?9)) <= 255 AND (SELECT COALESCE(SUM(length(CAST(value AS BLOB))),0) FROM json_each(?9)) <= 1020 AND NOT EXISTS (SELECT 1 FROM json_each(?9) WHERE length(CAST(value AS BLOB)) > 512 OR (length(value) = 0 AND json_array_length(?9) <> 1)) AS accepted").get(value.expectedRevision??null,row.current,value.instanceId??null,row.live,value.entityId??null,Number(row.fieldPresent),row.route,value.windowId??null,JSON.stringify(value.nameParts??[])) as {accepted:number|null};
  expect(valid && result.accepted===1,row.id+' '+row.route).toBe(row.accepted);
 }} finally {db.close();}
});
