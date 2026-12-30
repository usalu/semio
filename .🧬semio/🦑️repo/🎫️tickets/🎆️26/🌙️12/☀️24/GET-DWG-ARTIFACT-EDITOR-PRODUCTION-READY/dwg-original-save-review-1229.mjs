import { createHash } from 'node:crypto';
import assert from 'node:assert/strict';
const base = '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️24/GET-DWG-ARTIFACT-EDITOR-PRODUCTION-READY/';
const source = '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx';
const expected = '9446ef52060557fff9db7eeefc6c32d3e2f481781e94c03bade246033faaf6ec';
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
const { createPatch, applyPatch, reversePatch, parsePatch } = await import("diff");
const before = await Bun.file(source).text();
const patch = parsePatch(await Bun.file(base + "dwg-original-save-replay-reverse-1506.patch").text());
assert.equal(patch.length,1);
const q=reversePatch(patch[0]); const reverseCandidate=applyPatch(before,{...q,hunks:q.hunks.slice(1)},{fuzzFactor:0});
const {diffLines}=await import("diff");console.log(diffLines(reverseCandidate,next).filter(x=>x.added||x.removed).map(x=>({added:x.added,removed:x.removed,value:x.value})));
if(process.argv.includes("--apply")) await Bun.write(base + "dwg-original-save-replay-reverse-1229.patch", createPatch(source,next,before,"restored","replayed"));
assert.equal(hash(await Bun.file(source).text()),expected,'scope changed during preparation');
if (process.argv.includes('--apply')) { await Bun.write(source,next); console.log(JSON.stringify({applied:true,before:expected,after:hash(next)})); }
else console.log(JSON.stringify({applied:false,before:expected,after:hash(next)}));
