import { createHash } from 'node:crypto';
import assert from 'node:assert/strict';
const base = '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️24/GET-DWG-ARTIFACT-EDITOR-PRODUCTION-READY/';
const source = '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx';
const expected = 'b2b1755da38f89278c2ba9948d95b1ffd43d1a8090f3c9745299028e98e35c58';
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
const { createPatch, diffLines } = await import("diff");
const before = await Bun.file(source).text();
const captured = await Bun.file("/Users/ueli/.l/3f08/c/d6441c29774c/" + source).text();
console.log(JSON.stringify({candidateVsCaptured:diffLines(captured,next).filter(x=>x.added||x.removed).map(x=>({kind:x.added?"added":"removed",lines:x.count,preview:x.value.slice(0,200)}))}));
if(process.argv.includes("--apply")) await Bun.write(base + "dwg-original-save-replay-reverse-1243.patch", createPatch(source,next,before,"restored","replayed"));
assert.equal(hash(await Bun.file(source).text()),expected,'scope changed during preparation');
if (process.argv.includes('--apply')) { await Bun.write(source,next); console.log(JSON.stringify({applied:true,before:expected,after:hash(next)})); }
else console.log(JSON.stringify({applied:false,before:expected,after:hash(next)}));
