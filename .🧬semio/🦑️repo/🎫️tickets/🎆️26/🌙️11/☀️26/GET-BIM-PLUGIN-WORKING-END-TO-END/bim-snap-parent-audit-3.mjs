import fs from 'node:fs';
import {landChangesetV1} from '../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts';
const ticket=import.meta.dirname, g=ticket+'/🗑️generated', root='/Users/ueli/.l/3f08/c/11ee309f406c', sha=b=>Bun.SHA256.hash(b,'hex');
const anchor=JSON.parse(fs.readFileSync(g+'/ame-source.json','utf8'));
if(anchor.stage!=='am'||anchor.snapshot!==root||anchor.sourceCut!=='11ee309f406c95cbf112c7ba8ec810dcac07810c88033397afe5377387a3c7d0')throw Error('wrong parent');
const parents=new Map();
for(const stage of [...fs.readdirSync(g+'/am').sort().map(n=>'am/'+n),'rff','ime','preview','export','compiler']){const dir=g+'/'+stage;for(const row of landChangesetV1(dir).entries)parents.set(row.path,{row,dir});}
const draft=JSON.parse(fs.readFileSync(g+'/sheet-draft-0752.json','utf8'));
for(const row of draft.changes)parents.set(row.path,{row,dir:g+'/sheet'});
function parent(path){const saved=parents.get(path);if(!saved)return fs.readFileSync(root+'/'+path,'utf8');if(saved.row.op&&saved.row.op!=='write')throw Error('deleted');const name=saved.dir===g+'/sheet'?g+'/sheet-objects/'+saved.row.after:saved.dir+'/objects/'+saved.row.after;const bytes=fs.readFileSync(name);if(sha(bytes)!==saved.row.after)throw Error('bad object');return bytes.toString('utf8');}
const base='✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/';for(const suffix of ['🧵️gestures/🦀️.rs','📋️clipboard/🦀️.rs','🧵️gestures/🧲️snap/🦀️.rs']){const txt=parent(base+suffix), l=txt.split('\n');console.log(suffix,sha(txt));for(let i=0;i<l.length;i++)if(/fn rows_of|tool.admits =|let sight|plan::shows|fn excluded|snapshot.walls.iter/.test(l[i]))console.log(i+1,l.slice(Math.max(0,i-3),i+9).join('\n'));}
