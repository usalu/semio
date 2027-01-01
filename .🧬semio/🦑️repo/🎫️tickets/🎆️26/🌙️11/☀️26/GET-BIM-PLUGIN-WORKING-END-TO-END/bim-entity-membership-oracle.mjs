import { DatabaseSync } from 'node:sqlite';
import { readFileSync } from 'node:fs';
import { strict as assert } from 'node:assert';
import { createRequire } from 'node:module';
const require=createRequire('/Users/ueli/Documents/semio/package.json');
const Ajv=require('ajv');
const fixture=JSON.parse(readFileSync(new URL('./bim-entity-membership-vectors.json',import.meta.url)));
const schema=JSON.parse(readFileSync(new URL('./bim-entity-membership.schema.json',import.meta.url)));
assert.equal(new Ajv().validate(schema,fixture),true);
const db=new DatabaseSync(':memory:');
db.exec('CREATE TABLE entity (id TEXT, ordinal INTEGER, kind TEXT, library INTEGER, name TEXT)');
const insert=db.prepare('INSERT INTO entity VALUES (?, ?, ?, ?, ?)');
for(const row of [['w-south',0,'wall',0,'South'],['wt-300',1,'wall-type',1,'Wall type'],['membership-empty',0,'wall',0,''],['membership-long',0,'wall',0,'x'.repeat(65536)],['membership-collision',0,'wall',0,''],['membership-collision',1,'wall-type',1,'type'],['membership-note',2,'text-note',0,'']])insert.run(...row);
const lookup=db.prepare('SELECT kind, library FROM entity WHERE id = ? ORDER BY ordinal LIMIT 1');
for(const c of fixture.cases){const row=lookup.get(c.id);assert.equal(row?.kind??null,c.kind,c.id);assert.equal(row?Boolean(row.library):null,c.library,c.id)}
db.close();
console.log('Entity membership: SQLite and schema passed '+fixture.cases.length+' cases');
