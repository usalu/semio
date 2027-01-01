import { DatabaseSync } from 'node:sqlite';
import { readFileSync } from 'node:fs';
import { strict as assert } from 'node:assert';
import { createRequire } from 'node:module';
const require=createRequire('/Users/ueli/Documents/semio/package.json'); const Ajv=require('ajv');
const f=JSON.parse(readFileSync(new URL('./bim-section-cancel-dispatch-vectors.json',import.meta.url))); const schema=JSON.parse(readFileSync(new URL('./bim-section-cancel-dispatch.schema.json',import.meta.url))); assert.equal(new Ajv().validate(schema,f),true);
const db=new DatabaseSync(':memory:'); db.exec('CREATE TABLE payload (ordinal INTEGER, name TEXT, resident INTEGER)'); const put=db.prepare('INSERT INTO payload VALUES (?,?,1)'); f.order.forEach((v,i)=>put.run(i,v)); const first=db.prepare('SELECT name FROM payload WHERE resident=1 ORDER BY ordinal LIMIT 1'); const step=db.prepare('UPDATE payload SET resident=0 WHERE name=(SELECT name FROM payload WHERE resident=1 ORDER BY ordinal LIMIT 1) AND ?>0'); assert.equal(step.run(0).changes,0); assert.equal(first.get().name,f.order[0]); for(const expected of f.order){assert.equal(first.get().name,expected); assert.equal(step.run(1).changes,1)} assert.equal(first.get(),undefined); db.close(); console.log('Section cancellation dispatcher: 13 ordered slots and denial passed');
