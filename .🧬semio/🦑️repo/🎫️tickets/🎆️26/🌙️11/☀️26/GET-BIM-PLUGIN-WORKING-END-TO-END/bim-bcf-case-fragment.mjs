import fs from 'node:fs';
import {landChangesetV1} from '../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts';
const ticket=import.meta.dirname, g=ticket+'/🗑️generated', root='/Users/ueli/.l/3f08/c/11ee309f406c', sha=b=>Bun.SHA256.hash(b,'hex');
const anchor=JSON.parse(fs.readFileSync(g+'/ame-source.json','utf8'));
if(anchor.stage!=='am'||anchor.snapshot!==root||anchor.sourceCut!=='11ee309f406c95cbf112c7ba8ec810dcac07810c88033397afe5377387a3c7d0')throw Error('wrong parent');
const parents=new Map();
for(const stage of [...fs.readdirSync(g+'/am').sort().map(n=>'am/'+n),'rff','ime','preview','export','compiler']){const dir=g+'/'+stage;for(const row of landChangesetV1(dir).entries)parents.set(row.path,{row,dir});}
const draft=JSON.parse(fs.readFileSync(g+'/sheet-draft-0737.json','utf8'));
for(const row of draft.changes)parents.set(row.path,{row,dir:g+'/sheet'});
function parent(path){const saved=parents.get(path);if(!saved)return fs.readFileSync(root+'/'+path,'utf8');if(saved.row.op&&saved.row.op!=='write')throw Error('deleted');const name=saved.dir===g+'/sheet'?g+'/sheet-objects/'+saved.row.after:saved.dir+'/objects/'+saved.row.after;const bytes=fs.readFileSync(name);if(sha(bytes)!==saved.row.after)throw Error('bad object');return bytes.toString('utf8');}
const base='✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/';
const command=base+'🎮️commands/📥️import-issues/🦀️.rs',test=base+'🧪️tests/⌨️completeness/🦀️.rs';
function replaceOnce(s,a,b){if(s.split(a).length!==2)throw Error('anchor mismatch: '+a);return s.replace(a,b);}
let before=parent(command),after=before;
for(const [a,b] of [['self.known.contains_key(id.as_str())','self.known.contains_key(&guid_of(id))'],['self.said.contains(id.as_str())','self.said.contains(&guid_of(id))'],['self.known.get(&taken.issue)','self.known.get(&guid_of(&taken.issue))'],['self.known.contains_key(topic.guid.as_str())','self.known.contains_key(&guid_of(&topic.guid))']])after=replaceOnce(after,a,b);
const rows=[];function save(path,before,after){const digest=sha(after);const out=g+'/sheet-objects/'+digest;if(!fs.existsSync(out))fs.writeFileSync(out,after,{flag:'wx'});if(sha(fs.readFileSync(out))!==digest)throw Error('object mismatch');rows.push({stage:'guest',path,before:sha(before),after:digest,source:'object'});}
save(command,before,after);
before=parent(test);let live=fs.readFileSync(test,'utf8');const start='    let archive = semio_framework_deflate::zip_archive::ZipArchive::parse(foreign).expect(\"foreign archive\");';const end='    assert!(large.len() as u64 > expected[\"leastBytes\"].as_u64().expect(\"size\"), \"{DIRECTORY}\");';
if(live.split(start).length!==2||live.split(end).length!==2)throw Error('live fixture anchor');const block=start+live.split(start)[1].split(end)[0];after=replaceOnce(before,end,block+end);save(test,before,after);
const fragment=JSON.stringify(rows,null,2)+'\n';fs.writeFileSync(ticket+'/bim-bcf-case-fragment-0747.json',fragment);
console.log(JSON.stringify({fragment:sha(fragment),rows,live:rows.map(r=>({path:r.path,sha:sha(fs.readFileSync(r.path))}))},null,2));
