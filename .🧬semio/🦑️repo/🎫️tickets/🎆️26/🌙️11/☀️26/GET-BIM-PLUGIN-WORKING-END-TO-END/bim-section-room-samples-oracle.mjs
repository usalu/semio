import { DatabaseSync } from 'node:sqlite';
import { readFileSync } from 'node:fs';
import { strict as assert } from 'node:assert';
import { createRequire } from 'node:module';
const require=createRequire('/Users/ueli/Documents/semio/package.json'); const Ajv=require('ajv');
const f=JSON.parse(readFileSync(new URL('./bim-section-room-samples-vectors.json',import.meta.url)));const schema=JSON.parse(readFileSync(new URL('./bim-section-room-samples.schema.json',import.meta.url)));assert.equal(new Ajv().validate(schema,f),true);
const db=new DatabaseSync(':memory:');db.exec('CREATE TABLE vertex (ring INTEGER, pos INTEGER, x REAL, y REAL, PRIMARY KEY(ring,pos))');const put=db.prepare('INSERT INTO vertex VALUES (?,?,?,?)');for(const [r,ring] of [f.outer,...f.holes].entries())for(const [i,p] of ring.entries())put.run(r,i,p[0],p[1]);
const result=db.prepare(`WITH edges AS (SELECT a.x AS ax,a.y AS ay,b.x AS bx,b.y AS by FROM vertex a JOIN vertex b ON b.ring=a.ring AND b.pos=(a.pos+1) % (SELECT count(*) FROM vertex c WHERE c.ring=a.ring)), crossings AS (SELECT ax+(bx-ax)*(ay/(ay-by)) AS x FROM edges WHERE (ay>0)!=(by>0)), ordered AS (SELECT x,row_number() OVER (ORDER BY x) AS n FROM crossings) SELECT a.x AS left,b.x AS right FROM ordered a JOIN ordered b ON b.n=a.n+1 WHERE a.n%2=1 ORDER BY a.n`).all().map(row=>[row.left,row.right]);assert.equal(JSON.stringify(result),JSON.stringify(f.expected));db.close();console.log('Section room crossings: SQLite/schema passed');
