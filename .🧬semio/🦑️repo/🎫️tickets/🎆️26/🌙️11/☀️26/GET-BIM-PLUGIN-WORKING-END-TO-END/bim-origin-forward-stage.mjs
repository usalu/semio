import { readFile, writeFile, mkdir } from 'node:fs/promises';
import { createHash } from 'node:crypto';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const ticket = path.dirname(fileURLToPath(import.meta.url));
const hash = data => createHash('sha256').update(data).digest('hex');
const receipt = await readFile(path.join(ticket, '🗑️generated/bim-candidate-source.json'));
if (hash(receipt) !== '406d0412c0e039e97c0d03c8908417eb05f3116a5df7d838de9ddc4fc66acb5d') throw Error('Retained source receipt changed');
const root = JSON.parse(receipt).root;
const replace = (s, a, b) => { if (s.split(a).length !== 2) throw Error('Insertion point changed: ' + a); return s.replace(a,b); };
const shell = '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/';
const specs = [
  [shell+'🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts','37e44cc1a6cd464a5ed3824f04d35ef9e1c43fba132dec27b203c741746b3c46', s =>
    replace(s, '        operationLifecycle?.lifecycle?.taskTitle !== undefined,\n      );', '        operationLifecycle?.lifecycle?.taskTitle !== undefined,\n        action.originalPaint,\n      );')],
  [shell+'🛫️spawned-session/🟢️request-service-operation/🟦️.ts','cfb73529992b46ecae5825b5b3826f187a8712805da16de7d4fbf184e43e7080', s => {
    s = replace(s, '    observeOperation = false,\n  ) => {', '    observeOperation = false,\n    originalPaint?: import("@semio-tech/framework/browser-bundle/action-handoff").BrowserActorOriginalPaintV1,\n  ) => {');
    return replace(s, '        }), viewState, observeOperation, true);', '        }), viewState, observeOperation, true, originalPaint);');
  }],
  ['🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/📮️requests/🟦️.ts','f03e614fab1aa1e9076e8da5f0ed11ba36bf00f4a74eb377e38b0e240d8c50d1', s => {
    s = replace(s, 'viewState: PluginViewState, operationCompletion = false, publicationReceipt = false): Promise<BrowserActorActionResultV1> {', 'viewState: PluginViewState, operationCompletion = false, publicationReceipt = false, originalPaint?: import("../🟦️.ts").BrowserActorOriginalPaintV1): Promise<BrowserActorActionResultV1> {');
    s = replace(s, '      if (!operationCompletion && !publication) return request;', '      if (!operationCompletion && !publication && originalPaint === undefined) return request;');
    return replace(s, '...(publication ? { publicationReceipt: true } : {}) });', '...(publication ? { publicationReceipt: true } : {}), ...(originalPaint === undefined ? {} : { originalPaint }) });');
  }],
];
const output = path.join(ticket, '🗑️generated/bim-origin-forward-stage');
await mkdir(output, {recursive:true});
const changes = [];
for (const [file, before, transform] of specs) {
  const input = await readFile(path.join(root,file),'utf8');
  if (hash(input) !== before) throw Error('Source changed: ' + file);
  const result = transform(input), after = hash(result);
  await writeFile(path.join(output,after),result);
  changes.push({path:file,before,after,source:'object',stage:'host'});
}
await writeFile(path.join(output,'review.json'),JSON.stringify({schema:'semio.bim.source-layer-review/v1',changes},null,2)+'\n');
