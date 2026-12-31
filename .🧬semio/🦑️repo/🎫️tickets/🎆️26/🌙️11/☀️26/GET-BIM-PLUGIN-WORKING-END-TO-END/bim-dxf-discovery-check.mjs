import fs from 'node:fs';import assert from 'node:assert/strict';import Ajv2020 from 'ajv/dist/2020.js';import {Database} from 'bun:sqlite';
const t=import.meta.dirname, read=f=>JSON.parse(fs.readFileSync(t+'/'+f));
const fixture=read('bim-dxf-discovery-vectors.json'),schema=read('bim-dxf-discovery-vectors.schema.json');
const validate=new Ajv2020().compile(schema);assert.ok(validate(fixture),JSON.stringify(validate.errors));
const db=new Database(':memory:');
try{
 db.run('CREATE TABLE views (id TEXT PRIMARY KEY, kind TEXT, storey TEXT, detail TEXT)');
 db.run('CREATE TABLE underlays (id TEXT PRIMARY KEY, ordering INTEGER, visible INTEGER, file_exists INTEGER, host_kind TEXT, host TEXT)');
 for(const v of fixture.views)db.run('INSERT INTO views VALUES (?,?,?,?)',[v.id,v.kind,v.storey,v.detailOf]);
 for(const u of fixture.underlays)db.run('INSERT INTO underlays VALUES (?,?,?,?,?,?)',[u.id,u.order,+u.visible,+u.file,u.hostKind,u.host]);
 const query=db.query(`SELECT u.id FROM views v LEFT JOIN views p ON p.id=v.detail CROSS JOIN underlays u
 WHERE v.id=? AND u.visible=1 AND u.file_exists=1
 AND (CASE WHEN p.id IS NULL THEN v.kind ELSE p.kind END) IN ('Plan','CeilingPlan','Section','Elevation')
 AND ((u.host_kind='storey' AND (CASE WHEN p.id IS NULL THEN v.kind ELSE p.kind END) IN ('Plan','CeilingPlan')
       AND u.host=(CASE WHEN p.id IS NULL THEN v.storey ELSE p.storey END))
 OR (u.host_kind='view' AND (u.host=v.id OR u.host=v.detail)))
 ORDER BY u.ordering,u.id`);
 for(const v of fixture.views)assert.deepEqual(query.all(v.id).map(r=>r.id),fixture.expected[v.id]);
 console.log('AJV validated discovery vectors; independent SQLite visibility and ordering matched.');
}finally{db.close()}
