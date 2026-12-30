import { readFileSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';
const root=process.cwd(), read=p=>readFileSync(root+'/'+p,'utf8');
const pdf='✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/';
const renderer='🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/✍️input-views/🟦️.tsx';
const sources=[[pdf+'🖼️page/🧭️view-controls/🦀️.rs',['let mut finding = vec![','"set-query", "text"','button("pdf-view-find-previous"','button("pdf-view-find-next"']],[renderer,['const draftKey =','const pressed = event.nativeEvent.isComposing ? null','onKeyDown={(event) => { if (completionKey(event)) return; if (lawKey(event)) return;','dispatchTrigger(context, current, "commit", input)']],[ '🧰️framework/🔨️modules/🖱️ui/🧬️contract/🎬️action/🦀️.rs',['pub enum Trigger {','    Submit,','    RepeatLast,']]];
for(const [path,anchors] of sources){const s=read(path);for(const anchor of anchors){const first=s.indexOf(anchor);if(first<0||s.indexOf(anchor,first+anchor.length)>=0)throw Error('missing/nonunique anchor '+path+' '+anchor)}}
const cases=JSON.parse(readFileSync(new URL('./pdf-find-enter-vectors.json',import.meta.url)));
const schema=JSON.parse(readFileSync(new URL('./pdf-find-enter-schema.json',import.meta.url)));
const valid=new (createRequire(import.meta.url)('ajv'))().compile(schema);if(!valid(cases))throw Error(JSON.stringify(valid.errors));
const actual=cases.cases.map(x=>!x.enter||x.ctrl||x.meta||x.alt||x.composing||!x.bound||!x.enabled?null:x.shift?'previous':'next');
if(JSON.stringify(actual)!==JSON.stringify(cases.cases.map(x=>x.expected)))throw Error('neutral vector mismatch');
const result=spawnSync(process.env.PDF_ACCEPTANCE_PYTHON??'python3',[fileURLToPath(new URL('./pdf-find-enter-oracle.py',import.meta.url))],{input:JSON.stringify(cases),encoding:'utf8'});
if(result.status!==0||JSON.stringify(JSON.parse(result.stdout))!==JSON.stringify(actual))throw Error('independent oracle mismatch: '+result.stderr);
console.log('PASS source anchors, schema and '+actual.length+' neutral cases against Python; no product writes');
