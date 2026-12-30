import {test,expect} from 'bun:test';
import {Database} from 'bun:sqlite';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import Ajv from 'ajv';
import fixture from './wfc-codec-authority-cases.json' with {type:'json'};
import schema from './wfc-codec-authority.schema.json' with {type:'json'};

test('five authored bare codecs and app-scoped reactor authority remain distinct',()=>{
 expect(new Ajv().validate(schema,fixture)).toBe(true);
 const db=new Database(':memory:');try{
  db.exec('create table codecs(kind text primary key, snapshot text unique, mutation text unique, schema text unique)');
  for(const row of fixture.rows){
   db.query('insert into codecs values(?,?,?,?)').run(row.kind,row.snapshot,row.mutation,row.schema);
   const path=join(process.cwd(),'✏️s/🔌️plugins/🀄️wfc/🗿️artifacts',row.directory,'🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🦀️.rs'),source=readFileSync(path,'utf8');
   expect(source.replaceAll('crate::','').replace(/\s+/gu,''),row.kind).toContain(`bare_artifact_codec::<${row.snapshot},${row.mutation}>`);
   expect(source,row.kind).toContain(row.schema);
  }
  expect(db.query<{n:number},[]>('select count(*) n from codecs').get()!.n).toBe(5);
  const plugin='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin';
  const route=readFileSync(join(plugin,'⚛️reactor/🏃️runtime/🧰️ops/📄️document/🦀️.rs'),'utf8');
  const table=readFileSync(join(plugin,'📜️declaration/🪟️surface/🧬️artifact-codec-table-and-replay/🦀️.rs'),'utf8');
  expect(route).toContain('let definition = artifact_codec_owner(program, artifact_schema)?;');
  expect(route).toContain('program.app_codec(&definition.id)');
  expect(table).toContain('artifact_app_genesis_pair::<A>(document_id)');
  expect(table).toContain('A::reference_birth()');
 }finally{db.close();}
});
