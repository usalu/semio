import { DatabaseSync } from 'node:sqlite';
import { readFileSync } from 'node:fs';
import { strict as assert } from 'node:assert';
import { createRequire } from 'node:module';
const require=createRequire('/Users/ueli/Documents/semio/package.json'); const Ajv=require('ajv');
const fixture=JSON.parse(readFileSync(new URL('./bim-section-pick-work-vectors.json',import.meta.url)));
const schema=JSON.parse(readFileSync(new URL('./bim-section-pick-work.schema.json',import.meta.url)));
assert.equal(new Ajv().validate(schema,fixture),true);
const db=new DatabaseSync(':memory:');db.exec('CREATE TABLE shapes (id TEXT, x0 REAL, y0 REAL, x1 REAL, y1 REAL, vertices INTEGER)');
db.prepare('INSERT INTO shapes VALUES (?, ?, ?, ?, ?, ?)').run(fixture.shape,...fixture.bounds,5);
const work=db.prepare('SELECT coalesce(sum(vertices+1+2),0) AS visits FROM shapes').get();
assert.equal(work.visits,fixture.expectedVisits);
const rows=db.prepare('SELECT id FROM shapes WHERE ? BETWEEN x0 AND x1 AND ? BETWEEN y0 AND y1 ORDER BY id').all(...fixture.hit);
assert.equal(JSON.stringify(rows.map(x=>x.id)),JSON.stringify(fixture.expectedIds));
for(const budget of fixture.budgets){if(budget===0)continue;const turns=Math.ceil(work.visits/budget);assert.ok(turns>0);assert.ok((turns-1)*budget<work.visits)}
db.close();console.log('Section prepared-pick work: SQLite and schema passed');
