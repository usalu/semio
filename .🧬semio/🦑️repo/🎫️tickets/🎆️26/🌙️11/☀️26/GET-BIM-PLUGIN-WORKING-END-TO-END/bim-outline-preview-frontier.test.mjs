import { readFileSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { DatabaseSync } from 'node:sqlite';
import assert from 'node:assert/strict';
const root=new URL('./🗑️generated/',import.meta.url), blob=readFileSync(new URL('bim-outline-preview-epoch-v3.json',root));
assert.equal(createHash('sha256').update(blob).digest('hex'),'c25e11fcf38e481103cca205bd6126c540b08c53109647650db32175e9d296f4');
const rows=JSON.parse(blob).changes;
const source = part => {const row=rows.find(row=>row.path.includes(part));assert.ok(row);const bytes=readFileSync(new URL('sheet-objects/'+row.after,root));assert.equal(createHash('sha256').update(bytes).digest('hex'),row.after);return bytes.toString();};
assert.ok(source('📐️owner-contract-and-mutation').includes('self.authority.presentation_epoch(self.generation, self.preview_epoch)'));
assert.ok(source('🗄️store-owners').includes('preview_epoch:epoch,snapshot:read'));
assert.ok(source('🎟️capture').includes('capture_original_header(target,preview_epoch,cx'));
assert.ok(source('📬️typed-operation-unit').includes('authority.snapshot.preview_epoch() == self.stores.window_config_store.preview_visible_epoch'));
const vectors=JSON.parse(readFileSync(new URL('./bim-outline-preview-frontier-vectors.json',import.meta.url),'utf8')).cases;
const db=new DatabaseSync(':memory:'),oracle=db.prepare('SELECT ?1=?2 AND ?2=?3 AND ?4=?5 AND ?5=?6 AND ?7=?8 AND ?8=?9 AS accepted');
for(const row of vectors){const [s,c,l]=[row.shown,row.captured,row.live];const actual=s.every((v,i)=>v===c[i] && c[i]===l[i]);assert.equal(actual,row.accepted,row.name);assert.equal(Boolean(oracle.get(s[0],c[0],l[0],s[1],c[1],l[1],s[2],c[2],l[2]).accepted),row.accepted,row.name+' SQLite');}
db.close();console.log('Verified staged preview source and '+vectors.length+' frontier vectors against SQLite');
