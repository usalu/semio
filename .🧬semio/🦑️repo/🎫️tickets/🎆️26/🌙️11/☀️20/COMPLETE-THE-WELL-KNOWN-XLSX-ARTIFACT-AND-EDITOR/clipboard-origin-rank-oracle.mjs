import { readFile } from 'node:fs/promises';
import { DatabaseSync } from 'node:sqlite';
const cases=JSON.parse(await readFile(new URL('./clipboard-origin-rank.json',import.meta.url),'utf8'));
const db=new DatabaseSync(':memory:');
db.exec('CREATE TABLE entries (k TEXT PRIMARY KEY, value INTEGER NOT NULL)');
const add=db.prepare('INSERT INTO entries VALUES (?,?) ON CONFLICT(k) DO UPDATE SET value=excluded.value');
const rank=db.prepare('SELECT COUNT(*) AS n FROM entries WHERE k < ? COLLATE BINARY');
const find=db.prepare('SELECT value FROM entries WHERE k = ? COLLATE BINARY');
for(const c of cases){db.exec('DELETE FROM entries');c.keys.forEach((v,i)=>add.run(v,i));const row=find.get(c.query);const actual=row?{rank:Number(rank.get(c.query).n),lastValue:row.value}:null;if(JSON.stringify(actual)!==JSON.stringify(c.expected))throw Error('rank mismatch');}
db.close();
