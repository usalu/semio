import fs from 'node:fs';
import path from 'node:path';
import {landChangesetV1} from '../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts';
const ticket=import.meta.dirname, g=ticket+'/🗑️generated', root='/Users/ueli/.l/3f08/c/11ee309f406c', sha=b=>Bun.SHA256.hash(b,'hex');
const anchor=JSON.parse(fs.readFileSync(g+'/ame-source.json','utf8'));
if(anchor.stage!=='am'||anchor.snapshot!==root||anchor.sourceCut!=='11ee309f406c95cbf112c7ba8ec810dcac07810c88033397afe5377387a3c7d0')throw Error('wrong parent');
const parents=new Map();
for(const stage of [...fs.readdirSync(g+'/am').sort().map(n=>'am/'+n),'rff','ime','preview','export','compiler']){const dir=g+'/'+stage;for(const row of landChangesetV1(dir).entries)parents.set(row.path,{row,dir});}
const draft=JSON.parse(fs.readFileSync(g+'/sheet-draft-1614.json','utf8'));
for(const row of draft.changes)parents.set(row.path,{row,dir:g+'/sheet'});
function parent(p){const saved=parents.get(p);if(!saved)return fs.readFileSync(root+'/'+p,'utf8');if(saved.row.op&&saved.row.op!=='write')throw Error('deleted');const name=saved.dir===g+'/sheet'?g+'/sheet-objects/'+saved.row.after:saved.dir+'/objects/'+saved.row.after;const bytes=fs.readFileSync(name);if(sha(bytes)!==saved.row.after)throw Error('bad object');return bytes.toString('utf8');}
const base='✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🖇️underlay-kit/', rows=[];
function change(p,edit){let before;try{before=parent(p)}catch(e){if(e.code!=='ENOENT')throw e;before=null}const after=edit(before),digest=sha(after),out=g+'/sheet-objects/'+digest;if(before===after)throw Error('unchanged');if(!fs.existsSync(out))fs.writeFileSync(out,after,{flag:'wx'});if(sha(fs.readFileSync(out))!==digest)throw Error('bad object');rows.push({stage:'guest',path:p,before:before===null?null:sha(before),after:digest,source:'object'});}
change(base+"🔤️stroke-font/🦀️.rs",s=>s+fs.readFileSync(ticket+"/bim-dxf-font-cursor.rs","utf8"));
change(base+"🧪️tests/🔬️unit/🦀️.rs",s=>s+fs.readFileSync(ticket+"/bim-dxf-font-test.rs","utf8"));
change(base+"🧪️tests/🔬️unit/🧫️font-cursor.json",s=>{if(s!==null)throw Error("exists");return fs.readFileSync(ticket+"/bim-dxf-font-vectors.json","utf8")});
change(base+"🧪️tests/🔬️unit/🧫️font-cursor.schema.json",s=>{if(s!==null)throw Error("exists");return fs.readFileSync(ticket+"/bim-dxf-font-vectors.schema.json","utf8")});
const fragment=JSON.stringify(rows,null,2)+"\n";fs.writeFileSync(ticket+"/bim-dxf-font-draft.json",fragment);console.log(JSON.stringify({fragment:sha(fragment),rows},null,2));
