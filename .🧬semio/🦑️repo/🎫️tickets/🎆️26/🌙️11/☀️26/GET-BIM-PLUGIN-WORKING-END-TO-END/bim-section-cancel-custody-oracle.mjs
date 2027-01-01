import { DatabaseSync } from 'node:sqlite';
import { readFileSync } from 'node:fs';
import { strict as assert } from 'node:assert';
import { createRequire } from 'node:module';
const require=createRequire('/Users/ueli/Documents/semio/package.json'); const Ajv=require('ajv');
const f=JSON.parse(readFileSync(new URL('./bim-section-cancel-custody-vectors.json',import.meta.url)));const schema=JSON.parse(readFileSync(new URL('./bim-section-cancel-custody.schema.json',import.meta.url)));assert.equal(new Ajv().validate(schema,f),true);
const db=new DatabaseSync(':memory:');db.exec('CREATE TABLE frontier (closed INTEGER); INSERT INTO frontier VALUES (0); CREATE TABLE payload (name TEXT PRIMARY KEY,resident INTEGER);');const put=db.prepare('INSERT INTO payload VALUES (?,1)');for(const name of f.slots)put.run(name);
const admit=db.prepare('UPDATE payload SET resident=0 WHERE name=? AND ?>0 AND (SELECT closed FROM frontier)=1');for(const name of f.slots)assert.equal(admit.run(name,1).changes,0);db.exec('UPDATE frontier SET closed=1');for(const name of f.slots)assert.equal(admit.run(name,f.deniedItems).changes,0);assert.equal(db.prepare('SELECT count(*) AS n FROM payload WHERE resident=1').get().n,f.slots.length);db.close();console.log('Section cancellation custody: SQLite/schema passed '+f.slots.length+' denied slots and cursor gate');
