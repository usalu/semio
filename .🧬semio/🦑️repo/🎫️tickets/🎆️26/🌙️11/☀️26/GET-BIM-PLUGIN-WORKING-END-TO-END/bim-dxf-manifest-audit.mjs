import fs from 'node:fs';
import {landChangesetV1} from '../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts';
const ticket=import.meta.dirname, g=ticket+'/🗑️generated', root='/Users/ueli/.l/3f08/c/11ee309f406c', sha=b=>Bun.SHA256.hash(b,'hex');
const anchor=JSON.parse(fs.readFileSync(g+'/ame-source.json','utf8'));
if(anchor.stage!=='am'||anchor.snapshot!==root||anchor.sourceCut!=='11ee309f406c95cbf112c7ba8ec810dcac07810c88033397afe5377387a3c7d0')throw Error('wrong parent');
const parents=new Map();
for(const stage of [...fs.readdirSync(g+'/am').sort().map(n=>'am/'+n),'rff','ime','preview','export','compiler']){const dir=g+'/'+stage;for(const row of landChangesetV1(dir).entries)parents.set(row.path,{row,dir});}
const draft=JSON.parse(fs.readFileSync(g+'/sheet-draft-0819.json','utf8'));
for(const row of draft.changes)parents.set(row.path,{row,dir:g+'/sheet'});
function parent(path){const saved=parents.get(path);if(!saved)return fs.readFileSync(root+'/'+path,'utf8');if(saved.row.op&&saved.row.op!=='write')throw Error('deleted');const name=saved.dir===g+'/sheet'?g+'/sheet-objects/'+saved.row.after:saved.dir+'/objects/'+saved.row.after;const bytes=fs.readFileSync(name);if(sha(bytes)!==saved.row.after)throw Error('bad object');return bytes.toString('utf8');}
const projectRoot='✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/';for(const f of ['📄️sheets/📦️packages/🦀️rust/Cargo.toml','📄️sheets/🖋️dxf/📦️packages/🦀️rust/Cargo.toml']){let t=parent(projectRoot+f);console.log(f,sha(t));console.log(t.split('\n').filter(l=>['model-svg','framework-value','model-sheets','serde_json'].some(k=>l.includes(k))).join('\n'));}
