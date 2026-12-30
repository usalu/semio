import { readFileSync } from 'node:fs';
import { strict as assert } from 'node:assert';
const p='🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📡️operation-subscriptions/🟦️.ts';
const source=readFileSync(p,'utf8'),start=source.indexOf('function attributedEffectOwnerV1<'),end=source.indexOf('\n}',start);assert.ok(start>=0&&end>start);
const code=new Bun.Transpiler({loader:'ts'}).transformSync(source.slice(start,end+2));
const run=new Function('shellOperationCauseV1',code+'\nreturn attributedEffectOwnerV1;')(()=>7);
const reservation={};const owner={inputSeq:null,heldMedia:undefined};const actual=run(owner,{pluginId:'pdf',instanceId:3},5n);
assert.equal(actual.inputSeq,7);assert.equal(actual.heldMedia,reservation,'operation completion must retain original held admission');
