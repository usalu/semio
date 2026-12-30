import { createHash } from 'node:crypto';
import assert from 'node:assert/strict';
const base = '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️24/GET-DWG-ARTIFACT-EDITOR-PRODUCTION-READY/';
const source = '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx';
const expected = 'e010a1daa6b438d4ceb1394d38ad2702998882588791c5cccee375602e5cd7e0';
const hash = text => createHash('sha256').update(text).digest('hex');
let draft = await Bun.file(base + 'dwg-original-save-held-draft.mjs').text();
function replace(a,b) { assert.equal(draft.split(a).length,2,'draft source changed'); draft = draft.replace(a,b); }
replace('04093bc2b5db66b2a9af1d3ccd47c27b2827f32601f77217d05931577e1671b0',expected);
const first = draft.indexOf('const helperPath=');
const end = draft.indexOf('edit("holdOriginalNaturalFileV1, findOriginalNaturalFileV1, forgetOriginalNaturalFileV1 } from",',first);
assert.ok(first >= 0 && end > first); draft = draft.slice(0,first) + draft.slice(end);
const rev = draft.indexOf('const revisionCode =');
const transpile = draft.indexOf('new Bun.Transpiler({loader:"tsx"})',rev);
assert.ok(rev >= 0 && transpile > rev); draft = draft.slice(0,rev) + draft.slice(transpile);
replace('console.log(JSON.stringify({scopeDraft:sha(s),helperDraft:sha(helper),status:"held; no product write"}));\n\nexport { s, helper };','export { s };');
const module = await import('data:text/javascript;base64,'+Buffer.from(draft).toString('base64'));
const next = module.s;
assert.equal(hash(await Bun.file(source).text()),expected,'scope changed during preparation');
if (process.argv.includes('--apply')) { await Bun.write(source,next); console.log(JSON.stringify({applied:true,before:expected,after:hash(next)})); }
else console.log(JSON.stringify({applied:false,before:expected,after:hash(next)}));
