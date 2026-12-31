import fs from 'node:fs';import assert from 'node:assert/strict';import Ajv2020 from 'ajv/dist/2020.js';import {Database} from 'bun:sqlite';
const t=import.meta.dirname,g=t+'/🗑️generated', rows=JSON.parse(fs.readFileSync(t+'/bim-dxf-mixed-mount-draft.json'));
const read=tail=>{const row=rows.find(x=>x.path.endsWith(tail));return JSON.parse(fs.readFileSync(g+'/sheet-objects/'+row.after))};
const data=read('🧫️retire.json'),schema=read('🧫️retire.schema.json'),validate=new Ajv2020().compile(schema);assert.ok(validate(data),JSON.stringify(validate.errors));
const db=new Database(':memory:');
try{
 db.run('CREATE TABLE blocks (id INTEGER PRIMARY KEY)');db.run('CREATE TABLE paths (block INTEGER, ordinal INTEGER, points INTEGER)');
 for(const block of data.blocks){db.run('INSERT INTO blocks VALUES (?)',[block.id]);for(let i=0;i<block.paths;i++)db.run('INSERT INTO paths VALUES (?, ?, 1)',[block.id,i]);}
 for(let i=0;i<data.done.length;i++){
  const block=db.query('SELECT id FROM blocks ORDER BY id DESC LIMIT 1').get();
  const done=!block;
  if(block){const row=db.query('SELECT ordinal, points FROM paths WHERE block=? ORDER BY ordinal DESC LIMIT 1').get(block.id);
   if(!row)db.run('DELETE FROM blocks WHERE id=?',[block.id]);else if(row.points)db.run('UPDATE paths SET points=points-1 WHERE block=? AND ordinal=?',[block.id,row.ordinal]);else db.run('DELETE FROM paths WHERE block=? AND ordinal=?',[block.id,row.ordinal]);
  }
  const state=db.query('SELECT COUNT(*) AS paths, COALESCE(SUM(points),0) AS points FROM paths').get();
  assert.equal(state.paths,data.remaining[i]);assert.equal(state.points,data.pointsRemaining[i]);assert.equal(done,data.done[i]);
 }
 assert.equal(data.done.length,data.remaining.length);assert.equal(data.done.length,data.pointsRemaining.length);
 console.log('AJV fixture and independent SQLite cleanup simulation passed.');
}finally{db.close()}
