import { DatabaseSync } from 'node:sqlite';
import { readFileSync } from 'node:fs';
import { strict as assert } from 'node:assert';
import { createRequire } from 'node:module';
const require=createRequire('/Users/ueli/Documents/semio/package.json'); const Ajv=require('ajv');
const f=JSON.parse(readFileSync(new URL('./bim-section-outline-keys-vectors.json',import.meta.url)));const schema=JSON.parse(readFileSync(new URL('./bim-section-outline-keys.schema.json',import.meta.url)));assert.equal(new Ajv().validate(schema,f),true);
const huge=f.hugeChar.repeat(f.hugeLength),db=new DatabaseSync(':memory:');db.exec('CREATE TABLE shape (id TEXT, x0 REAL, y0 REAL, x1 REAL, y1 REAL)');const put=db.prepare('INSERT INTO shape VALUES (?,?,?,?,?)');put.run(f.shortIds[0],...f.otherBounds);put.run(f.repeated,...f.repeatBounds);put.run(f.repeated,...f.repeatBounds);put.run(huge,...f.hugeBounds);
const outline=db.prepare('SELECT DISTINCT id FROM shape WHERE length(CAST(id AS BLOB)) BETWEEN 1 AND 4096 ORDER BY id').all().map(row=>row.id);assert.equal(JSON.stringify(outline),JSON.stringify(f.shortIds));
const hit=db.prepare('SELECT id FROM shape WHERE ? BETWEEN x0 AND x1 AND ? BETWEEN y0 AND y1').get(...f.hugeHit);assert.equal(hit.id,huge);assert.equal(db.prepare('SELECT count(*) AS n FROM shape WHERE id=?').get(f.repeated).n,2);db.close();console.log('Section outline addressability: SQLite/schema passed');
