import { DatabaseSync } from 'node:sqlite';
import { readFileSync } from 'node:fs';
import { strict as assert } from 'node:assert';
import { createRequire } from 'node:module';
const require=createRequire('/Users/ueli/Documents/semio/package.json');const Ajv=require('ajv');
const v=JSON.parse(readFileSync(new URL('./bim-section-shape-retirement-vectors.json',import.meta.url)));const schema=JSON.parse(readFileSync(new URL('./bim-section-shape-retirement.schema.json',import.meta.url)));assert.equal(new Ajv().validate(schema,v),true);
const db=new DatabaseSync(':memory:');db.exec('CREATE TABLE custody (id TEXT PRIMARY KEY, resident INTEGER)');db.prepare('INSERT INTO custody VALUES (?,1)').run(v.shape);
const denied=db.prepare('UPDATE custody SET resident=0 WHERE id=? AND ?>0').run(v.shape,v.deniedItems);assert.equal(denied.changes,0);assert.equal(Boolean(db.prepare('SELECT resident FROM custody WHERE id=?').get(v.shape).resident),v.expectDenialRetains);
db.close();console.log('Section denied retirement custody: SQLite and schema passed');

const payloads=new DatabaseSync(':memory:');payloads.exec('CREATE TABLE payload (name TEXT PRIMARY KEY, resident INTEGER)');const put=payloads.prepare('INSERT INTO payload VALUES (?,1)');for(const name of ['active-shape','active-points','room-id'])put.run(name);const reject=payloads.prepare('UPDATE payload SET resident=0 WHERE name=? AND ?>0');for(const name of ['active-shape','active-points','room-id'])assert.equal(reject.run(name,v.deniedItems).changes,0);assert.equal(payloads.prepare('SELECT count(*) AS n FROM payload WHERE resident=1').get().n,3);payloads.close();console.log('Active Section payload custody: SQLite passed three denials');
