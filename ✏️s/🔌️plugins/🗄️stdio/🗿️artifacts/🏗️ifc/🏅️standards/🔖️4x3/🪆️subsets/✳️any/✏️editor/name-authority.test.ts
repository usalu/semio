import {expect,test} from 'bun:test';
import {Database} from 'bun:sqlite';
import Ajv from 'ajv/dist/2020';
import schema from './name-authority.schema.json';
import fixture from './name-authority-cases.json';

test('neutral selected Name route contract agrees with schema and SQLite',()=>{
 const validate=new Ajv({strict:true}).compile(schema),db=new Database(':memory:');
 try { for(const row of fixture.cases){
  const valid=validate(row.command);
  const value=row.command as {entityId?:string;expectedRevision?:string;instanceId?:number};
  db.exec('CREATE TEMP TABLE IF NOT EXISTS roster(id TEXT); DELETE FROM roster');for(const id of row.roster)db.query('INSERT INTO roster VALUES (?)').run(id);
  const result=db.query("SELECT ? = ? AND ? = ? AND (SELECT COUNT(*) FROM roster WHERE id = ?) = 1 AND ? = 1 AND ? <> 'raw-replacement' AS accepted").get(value.expectedRevision??null,row.current,value.instanceId??null,row.live,value.entityId??null,Number(row.fieldPresent),row.route) as {accepted:number|null};
  expect(valid && result.accepted===1,row.id+' '+row.route).toBe(row.accepted);
 }} finally {db.close();}
});
