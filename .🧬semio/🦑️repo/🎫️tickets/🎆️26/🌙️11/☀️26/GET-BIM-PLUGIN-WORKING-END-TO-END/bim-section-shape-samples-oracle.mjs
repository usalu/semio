import { DatabaseSync } from 'node:sqlite';
import { readFileSync } from 'node:fs';
import { strict as assert } from 'node:assert';
import { createRequire } from 'node:module';
const require=createRequire('/Users/ueli/Documents/semio/package.json'); const Ajv=require('ajv');
const f=JSON.parse(readFileSync(new URL('./bim-section-shape-samples-vectors.json',import.meta.url)));const schema=JSON.parse(readFileSync(new URL('./bim-section-shape-samples.schema.json',import.meta.url)));assert.equal(new Ajv().validate(schema,f),true);
const cases=JSON.parse(readFileSync(new URL('./🗑️generated/sheet-objects/567ebde3afca2306cab95b1a67c572966e3ebbbf51c6fde35b5eb39ccb14c73d',import.meta.url))).cases;const db=new DatabaseSync(':memory:');
const q=db.prepare('SELECT ? + ? * cos(atan2(?, ?) + ? * ? / ?) AS x, ? + ? * sin(atan2(?, ?) + ? * ? / ?) AS y');let checked=0;
for(const c of cases){for(const [i,x,y] of c.probes){let actual;if(i===c.count)actual={x:c.end[0],y:c.end[1]};else actual=q.get(c.center[0],c.radius,c.start[1]-c.center[1],c.start[0]-c.center[0],c.sweep,i,c.count,c.center[1],c.radius,c.start[1]-c.center[1],c.start[0]-c.center[0],c.sweep,i,c.count);const tol=Math.max(1,c.radius)*1e-12;assert.ok(Math.abs(actual.x-x)<=tol&&Math.abs(actual.y-y)<=tol,c.id);checked++}}db.close();console.log('Section curve sample geometry: SQLite/schema passed '+checked+' probes');
