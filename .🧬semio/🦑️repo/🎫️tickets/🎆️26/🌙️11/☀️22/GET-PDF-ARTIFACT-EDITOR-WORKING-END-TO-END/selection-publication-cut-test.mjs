import {readFileSync} from 'node:fs';
import {DatabaseSync} from 'node:sqlite';
import assert from 'node:assert/strict';
import {run} from './selection-publication-cut-model.mjs';
const cases=JSON.parse(readFileSync(new URL('./selection-publication-cut-vectors.json',import.meta.url)));
const db=new DatabaseSync(':memory:');db.exec('create table e(seq integer, kind text, instance text, value text)');const insert=db.prepare('insert into e values(?,?,?,?)');
const find=db.prepare(`
select p.value from e p where p.kind='pick' and p.instance=?1 and p.seq=(select max(q.seq) from e q where q.kind='pick' and q.instance=?1 and q.seq<?2)
and not exists(select 1 from e b where b.seq>p.seq and b.seq<?3 and (b.kind in ('commit','undo','redo','remote') or (b.kind='reconnect' and b.instance=?1)))
and (?4=0 or not exists(select 1 from e q where q.kind='pick' and q.instance=?1 and q.seq>?2 and q.seq<?3))`);
for(const c of cases){db.exec('delete from e');c.events.forEach(([kind,instance,value],i)=>insert.run(i,kind,instance??null,value??null));const sql=[];
 for(const [i,e] of c.events.entries())if(e[0]==='observe'){
  const capture=e[3]==='capture';const cap=capture?db.prepare("select max(seq) as seq from e where kind='capture' and instance=? and seq<?").get(e[1],i).seq:null;
  sql.push(capture&&cap===null?null:find.get(e[1],capture?cap:i,i,Number(capture))?.value??null);
 }
 assert.deepEqual(run(c.events),c.expected,c.name+' model');assert.deepEqual(sql,c.expected,c.name+' SQLite');console.log(c.name+': '+JSON.stringify(sql));
}
const b='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/';const read=n=>readFileSync(b+n,'utf8');
assert.ok(read('🧵️instance/📨️dispatch/📥️staging/📤️emit/🦀️.rs').includes('revalidate_interaction_on_document_change(identity).await?'));
assert.ok(read('🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🔁️stall-witness-and-unit-advance/🦀️.rs').includes('if !mounted.published_artifact||mounted.interaction_revalidated'));
assert.ok(read('⏪️time-travel/🧵️instance/🔄️reprojection-turns-and-base-watch/🦀️.rs').includes('if self.stores.store.generation() != generation'));
assert.ok(read('🧵️instance/🖼️render/📥️staging/🧭️interaction/🦀️.rs').includes('interaction_pruned_selection.take()'));
assert.ok(read('🧵️instance/🏪️stores/📥️staging/🖼️render/🦀️.rs').includes('if let Some(overlay) = &self.interaction_leftover_selection'));
db.close();console.log('five real publication, reprojection and overlay anchors verified');
