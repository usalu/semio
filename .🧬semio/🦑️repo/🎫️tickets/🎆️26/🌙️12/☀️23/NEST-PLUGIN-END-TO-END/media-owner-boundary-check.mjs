import { Database } from 'bun:sqlite';
import { readFileSync } from 'node:fs';
const fixture=JSON.parse(readFileSync(new URL('./media-owner-boundary.json',import.meta.url),'utf8'));
const db=new Database(':memory:');db.run('create table evidence(file text, fragment text, present integer)');const insert=db.prepare('insert into evidence values (?,?,?)');
for(const row of fixture.modules){const source=readFileSync(row.file,'utf8');for(const fragment of row.contains)insert.run(row.file,fragment,Number(source.includes(fragment)))}
const failures=db.query('select file,fragment from evidence where present = 0').all();if(failures.length)throw Error(JSON.stringify(failures));
console.log('media owner module/reexport and lifecycle accounting fragments: '+db.query('select count(*) as n from evidence').get().n+' checked by SQLite');
