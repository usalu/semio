import { Database } from 'bun:sqlite';
import { readFileSync } from 'node:fs';
const db=new Database(':memory:');
const q=db.query('SELECT (?1 IS ?3 AND ?2 IS ?4 AND ?1 IS ?5 AND ?2 IS ?6 AND ?7 IS ?8) AS valid');
let count=0;
for(const line of readFileSync(process.argv[2],'utf8').trim().split('\n').slice(1)){const c=line.split('\t'), args=c.slice(1,9).map(v=>v==='NULL'?null:v);if(q.get(...args).valid!==Number(c[9]))throw Error(c[0]);count++}
console.log('SQLite window-binding fixture cases passed: '+count);
