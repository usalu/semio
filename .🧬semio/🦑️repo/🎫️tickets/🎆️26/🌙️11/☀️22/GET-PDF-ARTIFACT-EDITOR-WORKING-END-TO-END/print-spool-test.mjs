import {readFileSync} from 'node:fs';
import {DatabaseSync} from 'node:sqlite';
import assert from 'node:assert/strict';
import {PrintSpool} from './print-spool-model.ts';
const corpus=JSON.parse(readFileSync(new URL('./print-spool-cases.json',import.meta.url)));
const db=new DatabaseSync(':memory:');
db.exec('create table e(seq integer, kind text, owner text, page integer, off integer, data text, len integer, last integer, grantBytes integer, pages integer)');
const insert=db.prepare('insert into e values(?,?,?,?,?,?,?,?,?,?)');
const query=db.prepare(`
with h as (select * from e where kind='start' order by seq limit 1),
f as (select * from e where kind='finish' order by seq limit 1),
c as (select e.* from e,h,f where e.kind='page' and e.seq>h.seq and e.seq<f.seq and e.len<=e.grantBytes and e.len<=?1),
bad as (
 select 1 from e,h,f where e.seq>h.seq and e.seq<=f.seq and (
   e.kind in ('cancel','replace','start') or (e.kind in ('page','finish') and e.owner<>h.owner) or
   (e.kind='page' and (e.len=0 or e.len>?1 or e.grantBytes<0 or e.page<0 or e.page>=h.pages or e.off<0 or
     e.page<>(select coalesce(sum(x.last),0) from c x where x.seq<e.seq) or
     e.off<>(select coalesce(sum(x.len),0) from c x where x.seq<e.seq and x.page=e.page)))
 ) limit 1
), rows as (select page,group_concat(data,'') as text from (select * from c order by seq) group by page order by page)
select case when exists(select 1 from h) and exists(select 1 from f) and not exists(select 1 from bad)
 and (select coalesce(sum(last),0) from c)=(select pages from h)
 and (select last from c order by seq desc limit 1)=1
 then (select group_concat(text,'|') from rows) else null end as result
`);
for(const c of corpus.cases){
 db.exec('delete from e');const spool=new PrintSpool(c.live??corpus.id,corpus.maxChunkBytes);
 for(const [i,e] of c.events.entries()){
  const before=spool.copied,status=spool.step(e.kind==='page'?{...e,data:Buffer.from(e.data,'utf8')}:e);
  if(e.kind==='page'){assert.ok(spool.copied-before<=e.grant,c.name+' grant');if(status==='pending')assert.equal(spool.copied,before,c.name+' pending');}
  insert.run(i,e.kind,e.id?JSON.stringify(e.id):null,e.page??null,e.offset??null,e.data??null,e.data===undefined?null:Buffer.byteLength(e.data),e.last===undefined?null:Number(e.last),e.grant??null,e.pages??null);
 }
 const oracle=query.get(corpus.maxChunkBytes).result;
 assert.equal(spool.result,c.expected,c.name+' model');assert.equal(oracle,c.expected,c.name+' sqlite');console.log(c.name+': '+(spool.result??'refused'));
}
db.close();
