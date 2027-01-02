import { readFile, writeFile, mkdir } from 'node:fs/promises';
import { createHash } from 'node:crypto';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const ticket = path.dirname(fileURLToPath(import.meta.url));
const hash = data => createHash('sha256').update(data).digest('hex');
const receipt = await readFile(path.join(ticket, '🗑️generated/bim-candidate-source.json'));
if (hash(receipt) !== '406d0412c0e039e97c0d03c8908417eb05f3116a5df7d838de9ddc4fc66acb5d') throw Error('Retained source receipt changed');
const root = JSON.parse(receipt).root;
const base = '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/';
const replace = (s, a, b) => { if (s.split(a).length !== 2) throw Error('Insertion point changed: ' + a); return s.replace(a,b); };
const specs = [
  ['🏛️ShellHost/🎯️input-ledger/🟦️.ts','bc0f216e73454aa3d3c8c2afab50626083d709a3f67af4699637e36addef3f2d', source => {
    source = replace(source, 'import type { ResolvedPluginViewState }', 'import type { BrowserActorOriginalPaintV1 } from "@semio-tech/framework/browser-bundle/action-handoff";\nimport type { ResolvedPluginViewState }');
    source = replace(source, '  controllerId: string;\n  action: string;\n  callerViewState?', '  controllerId: string;\n  action: string;\n  originalPaint?: BrowserActorOriginalPaintV1;\n  callerViewState?');
    return replace(source, '/** 🔏️ The one dispatcher', `/** 🖼️ Captures the supplied painted presentation before a window action enters deferred dispatch. */
export function capturePaintedWindowDispatchV1<Rest extends readonly unknown[], Out>(dispatch: (action: ShellInputActionV1, ...rest: Rest) => Out, windowId: string | undefined, source: BrowserActorOriginalPaintV1 | undefined): (action: ShellInputActionV1, ...rest: Rest) => Out {
  const paint = source === undefined ? undefined : Object.freeze({ mount: Object.freeze({ ...source.mount }), revision: source.revision });
  return (action, ...rest) => {
    const { originalPaint: _discard, ...input } = action;
    const owned = windowId === undefined ? input : inputActionWithWindowV1(input, windowId);
    return dispatch(paint === undefined ? owned : { ...owned, originalPaint: paint }, ...rest);
  };
}

/** 🔏️ The one dispatcher`);
  }],
  ['🗣️Interpreter/🟦️.tsx','a4975b796bed680c99a0a6931d979b2c81f38cf9e49f1df9de95250392ba6673', source => {
    source = replace(source, 'memo, Profiler, useCallback, useContext,', 'memo, Profiler, useCallback, useContext, useMemo,');
    source = replace(source, 'inputActionWithWindowV1, type ShellInputActionV1', 'capturePaintedWindowDispatchV1, type ShellInputActionV1');
    source = replace(source, 'localDocumentOwner = null, onAction, onIntent, requestContextMenu, queryDraft }:', 'localDocumentOwner = null, originalPaint, onAction, onIntent, requestContextMenu, queryDraft }:');
    source = replace(source, 'readonly localDocumentOwner?: LocalDocumentOwnerV1 | null } & Pick', 'readonly localDocumentOwner?: LocalDocumentOwnerV1 | null; readonly originalPaint?: import("@semio-tech/framework/browser-bundle/action-handoff").BrowserActorOriginalPaintV1 } & Pick');
    return replace(source, '  const ownedAction = useCallback((action: ShellInputActionV1, lifecycle?: ActionDispatchLifecycleV1) => onAction(windowId === undefined ? action : inputActionWithWindowV1(action, windowId), lifecycle), [onAction, windowId]);', '  const ownedAction = useMemo(() => capturePaintedWindowDispatchV1(onAction, windowId, originalPaint), [onAction, windowId, originalPaint]);');
  }],
];
const output = path.join(ticket, '🗑️generated/bim-outline-origin-stage');
await mkdir(output, {recursive:true});
const changes = [];
for (const [relative, before, transform] of specs) {
  const file = base + relative;
  const input = await readFile(path.join(root,file),'utf8');
  if (hash(input) !== before) throw Error('Source changed: ' + file);
  const result = transform(input), after = hash(result);
  await writeFile(path.join(output,after),result);
  changes.push({path:file,before,after,source:'object',stage:'host'});
}
await writeFile(path.join(output,'review.json'),JSON.stringify({schema:'semio.bim.source-layer-review/v1',changes},null,2)+'\n');
