import { readFileSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { DatabaseSync } from 'node:sqlite';
import assert from 'node:assert/strict';
const generated = new URL('./🗑️generated/',import.meta.url);
const fragment = readFileSync(new URL('bim-outline-config-epoch.json',generated));
assert.equal(createHash('sha256').update(fragment).digest('hex'),'ce7bfe4c89aec1e1ca1c7f12419a29bf88687c4386f2900faaa2c871538bb34f');
const rows=JSON.parse(fragment).changes;
const source = part => { const row=rows.find(row=>row.path.includes(part)); assert.ok(row); const bytes=readFileSync(new URL('sheet-objects/'+row.after,generated)); assert.equal(createHash('sha256').update(bytes).digest('hex'),row.after); return bytes.toString(); };
assert.ok(source('📐️owner-contract-and-mutation').includes('format!("{:016x}{generation:016x}", self.0)'));
assert.equal((source('🖥️play-app').match(/presentation_epoch()/g) ?? []).length,2);
assert.ok(source('🎮️commands/🌳️outline-page').includes("payload.anchor.rsplit_once('@')"));
const vectors=JSON.parse(readFileSync(new URL('./bim-outline-config-epoch-vectors.json',import.meta.url),'utf8')).cases;
const db=new DatabaseSync(':memory:');
const sql=db.prepare('SELECT ?1 IS NOT NULL AND ?2 IS NOT NULL AND ?3 IS NOT NULL AND ?1 = ?2 AND ?2 = ?3 AS accepted');
const token = value => value === null ? null : value.join('');
for(const row of vectors) {const [shown,captured,live]=[row.presented,row.captured,row.live].map(token);const actual=shown!==null && captured!==null && live!==null && shown===captured && captured===live;assert.equal(actual,row.accepted,row.name);assert.equal(Boolean(sql.get(shown,captured,live).accepted),row.accepted,row.name+' SQLite');}
db.close();
console.log('Verified staged epoch source and '+vectors.length+' committed configuration cases against SQLite');
