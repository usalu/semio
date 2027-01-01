import { DatabaseSync } from 'node:sqlite';
import { readFileSync } from 'node:fs';
import { strict as assert } from 'node:assert';
import { createRequire } from 'node:module';
const require=createRequire('/Users/ueli/Documents/semio/package.json');const Ajv=require('ajv');
const f=JSON.parse(readFileSync(new URL('./bim-section-outline-frontier-vectors.json',import.meta.url)));const schema=JSON.parse(readFileSync(new URL('./bim-section-outline-frontier.schema.json',import.meta.url)));assert.equal(new Ajv().validate(schema,f),true);
const db=new DatabaseSync(':memory:');db.exec('CREATE TABLE frontier (shape INTEGER, key TEXT, phase TEXT)');db.exec("INSERT INTO frontier VALUES (0,NULL,'copy')");
const copy=db.prepare("UPDATE frontier SET key=?,phase='birth' WHERE phase='copy' AND ?>0");assert.equal(copy.run(f.id,f.deniedItems).changes,0);let row=db.prepare('SELECT * FROM frontier').get();assert.equal(row.shape,0);assert.equal(row.key,null);
assert.equal(copy.run(f.id,1).changes,1);row=db.prepare('SELECT * FROM frontier').get();assert.equal(row.shape,0);assert.equal(row.key,f.id);
db.close();console.log('Section outline frontier: SQLite/schema custody checks passed');

const chunks=new DatabaseSync(':memory:');chunks.exec('CREATE TABLE chunks(case_id INTEGER, ordinal INTEGER, bytes BLOB)');const putChunk=chunks.prepare('INSERT INTO chunks VALUES (?,?,?)');let count=0;for(const [caseId,c] of f.cases.entries()){const id=c.prefix.repeat(c.count)+c.suffix,bytes=Buffer.from(id);let at=0,ordinal=0;while(at<bytes.length){let end=Math.min(at+256,bytes.length);while(end<bytes.length&&(bytes[end]&0xc0)===0x80)end--;assert.ok(end>at&&end-at<=256);assert.ok(end-at+1<=1024);const piece=bytes.subarray(at,end);new TextDecoder('utf-8',{fatal:true}).decode(piece);putChunk.run(caseId,ordinal++,piece);at=end;count++}const rows=chunks.prepare('SELECT bytes FROM chunks WHERE case_id=? ORDER BY ordinal').all(caseId);assert.equal(Buffer.concat(rows.map(row=>Buffer.from(row.bytes))).toString(),id)}chunks.close();console.log('Section UTF-8 frontier: SQLite/schema passed '+count+' bounded chunks');
