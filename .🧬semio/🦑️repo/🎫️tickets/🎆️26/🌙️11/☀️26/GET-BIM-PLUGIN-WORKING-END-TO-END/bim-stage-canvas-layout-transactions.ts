import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

const ticket = import.meta.dirname;
const generated = join(ticket, "🗑️generated");
const dir = "🧰️framework/🔨️modules/🖱️ui/🧱️elements/🎨️Canvas";
const sha = (bytes: string | Uint8Array) => Bun.SHA256.hash(bytes, "hex");
const native = "94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01";
const base = await readFile(join(generated, "bim-candidate-source-1625.json"));
assert.equal(sha(base), native);
const { root } = JSON.parse(base.toString());
const out = join(generated, "bim-shell-ordered-retirement-stage");
await mkdir(out, { recursive: true });
const rows: {path:string;before:string|null;after:string;source:"object";stage:"host"}[] = [];

/** 🧰️ Reads the exact retained preimage for a Canvas edit. */
async function before(file: string, pin: string) {
  const b = await readFile(join(root, dir, file));
  assert.equal(sha(b), pin, file);
  return b.toString("utf8");
}

/** 🧷️ Requires one occurrence of an insertion or replacement anchor. */
function replace(source: string, anchor: string, replacement: string) {
  assert.equal(source.split(anchor).length, 2, anchor);
  return source.replace(anchor, replacement);
}

/** 🗃️ Stages a parsed immutable Canvas source object. */
async function save(file: string, content: string, pin: string | null, sourceDirectory = dir) {
  new Bun.Transpiler({ loader: file.endsWith(".tsx") ? "tsx" : "ts" }).transformSync(content);
  const after = sha(content);
  await writeFile(join(out, after), content);
  rows.push({ path: sourceDirectory + "/" + file, before: pin, after, source: "object", stage: "host" });
}

const ownerFile = "🧭️mode-layout-state-and-sync/transactions.ts";
await assert.rejects(readFile(join(root, dir, ownerFile)), { code: "ENOENT" });
await save(ownerFile, await readFile(join(ticket, "bim-canvas-layout-transactions.ts"), "utf8"), null);

const admissionFile = "🚪️close-admission/🟦️.ts";
const admissionPin = "b4fab9f7c0c98286f8d5c6cf2df98e83990e8f1ec6e46aab715fa0a80266bb33";
let admission = await before(admissionFile, admissionPin);
admission = 'import type { WindowLayoutNode } from "@semio-tech/ui-layout";\nimport type { CanvasCloseReceipt } from "../🧭️mode-layout-state-and-sync/transactions.ts";\n\n' + admission;
admission = replace(admission, 'export type WindowCloseRequestV1 = (windowId: string) => boolean | void | Promise<boolean | void>;',
  `type Receipt = CanvasCloseReceipt<WindowLayoutNode>;
export type WindowCloseAcceptedV1 = Readonly<{ onCommitted(receipt: Receipt): void; onAbandoned(): void }>;
type WindowCloseDecision = boolean | void | WindowCloseAcceptedV1;
export type WindowCloseRequestV1 = (windowId: string, isCurrent: () => boolean) => WindowCloseDecision | Promise<WindowCloseDecision>;
type WindowCloseAttempt = Readonly<{ owner: object; request(): ReturnType<WindowCloseRequestV1>; commit(): Receipt | null; notify(receipt: Receipt): void }>;`);
admission = replace(admission, 'request?: WindowCloseRequestV1; commit: (windowId: string) => void;', 'prepare: (windowId: string) => WindowCloseAttempt | null;');
admission = replace(admission, 'new Map<string, Promise<void>>()', 'new Map<object, Promise<void>>()');
admission = replace(admission, '      const held = pending.get(windowId);', `      const attempt = port.prepare(windowId);
      if (!attempt) return Promise.resolve();
      const { owner } = attempt;
      const held = pending.get(owner);`);
admission = replace(admission, 'await port.request?.(windowId);', 'await attempt.request();');
admission = replace(admission, '          if (live && decision !== false) port.commit(windowId);', `          let receipt: Receipt | null = null;
          try {
            if (live && decision !== false) receipt = attempt.commit();
          } finally {
            if (receipt) {
              try {
                if (typeof decision === "object") decision.onCommitted(receipt);
              } finally { attempt.notify(receipt); }
            } else if (typeof decision === "object") decision.onAbandoned();
          }`);
admission = replace(admission, 'pending.delete(windowId)', 'pending.delete(owner)');
admission = replace(admission, 'pending.set(windowId, work)', 'pending.set(owner, work)');
await save(admissionFile, admission, admissionPin);

const stateFile = "🧭️mode-layout-state-and-sync/🟦️.tsx";
const statePin = "858cb45a46271e1d2e12f70225ab3e8150c8a5f01e5de5143ee07464d026fcec";
let state = await before(stateFile, statePin);
state = replace(state, 'WindowStackCorner, setActiveWindow', 'WindowStackCorner, applyWindowLayoutOp, collectWindowIds, setActiveWindow');
state = 'import { createCanvasLayoutTransactions, type CanvasWindowOwner } from "./transactions.ts";\n' + state;
state = replace(state, '  const [layoutState, setLayoutState] = reactHostPort.useState<WindowLayoutNode>(() => initialLayout);', `  const [layoutState, setRenderedLayout] = reactHostPort.useState<WindowLayoutNode>(() => initialLayout);
  const [layoutOwner] = reactHostPort.useState(() => createCanvasLayoutTransactions(initialLayout, collectWindowIds));
  const layoutStateRef = reactHostPort.useRef(initialLayout);
  const publishLayout = reactHostPort.useCallback((next: WindowLayoutNode) => {
    layoutStateRef.current = next;
    setRenderedLayout(next);
  }, []);
  const setLayoutState = reactHostPort.useCallback((update: WindowLayoutNode | ((previous: WindowLayoutNode) => WindowLayoutNode)) => {
    const next = typeof update === "function" ? update(layoutOwner.read()) : update;
    layoutOwner.replace(next);
    publishLayout(next);
  }, [layoutOwner, publishLayout]);
  const commitWindowClose = reactHostPort.useCallback((owner: CanvasWindowOwner) => {
    const receipt = layoutOwner.close(owner, layout => applyWindowLayoutOp(layout, { op: "closeWindow", windowId: owner.windowId }));
    if (receipt) publishLayout(receipt.layout);
    return receipt;
  }, [layoutOwner, publishLayout]);`);
state = replace(state, '  const layoutStateRef = reactHostPort.useRef(layoutState);\n', '');
state = replace(state, '  layoutStateRef.current = layoutState;\n', '');
state = replace(state, '  reactHostPort.useEffect(() => {\n    const layoutChanged', '  reactHostPort.useLayoutEffect(() => {\n    const layoutChanged');
state = replace(state, '[layout, layoutKey, layoutGeometryKey, windows, windowsKey]);', '[layout, layoutKey, layoutGeometryKey, windows, windowsKey, setLayoutState]);');
state = replace(state, '[activeWindowId]);', '[activeWindowId, setLayoutState]);');
state = replace(state, 'return { stackDropElementsRef, setLayoutState,', 'return { stackDropElementsRef, setLayoutState, layoutOwner, commitWindowClose,');
await save(stateFile, state, statePin);

const callbacksFile = "🖱️mode-drag-and-window-callbacks/🟦️.tsx";
const callbacksPin = "c6cecae633c79e03f9518fdbc27bd640fa502d7d53dc629d9c9293789656dde2";
let callbacks = await before(callbacksFile, callbacksPin);
callbacks = 'import type { CanvasCloseReceipt } from "../🧭️mode-layout-state-and-sync/transactions.ts";\n' + callbacks;
callbacks = replace(callbacks, 'onWindowClose, setMaximizedStackPath, modeBodyRef', 'onWindowClose, onWindowCloseCommitted, layoutOwner, commitWindowClose, setMaximizedStackPath, modeBodyRef');
callbacks = replace(callbacks, '"stackDropElementsRef" | "setLayoutState" | "setMaximizedStackPath"', '"stackDropElementsRef" | "setLayoutState" | "layoutOwner" | "commitWindowClose" | "setMaximizedStackPath"');
callbacks = replace(callbacks, 'readonly onWindowClose: WindowCloseRequestV1 | undefined })', 'readonly onWindowClose: WindowCloseRequestV1 | undefined; readonly onWindowCloseCommitted?: (receipt: CanvasCloseReceipt<WindowLayoutNode>) => void })');
callbacks = replace(callbacks, `  const closeOwnerRef = reactHostPort.useRef({ activeWindowId, onActiveWindowChange, onWindowClose });
  closeOwnerRef.current = { activeWindowId, onActiveWindowChange, onWindowClose };`, `  const closeOwnerRef = reactHostPort.useRef({ activeWindowId, onActiveWindowChange, onWindowClose, onWindowCloseCommitted });
  reactHostPort.useLayoutEffect(() => {
    closeOwnerRef.current = { activeWindowId, onActiveWindowChange, onWindowClose, onWindowCloseCommitted };
  }, [activeWindowId, onActiveWindowChange, onWindowClose, onWindowCloseCommitted]);`);
callbacks = replace(callbacks, `      request: windowId => closeOwnerRef.current.onWindowClose?.(windowId),
      commit: windowId => setLayoutState(prev => {
        const next = applyWindowLayoutOp(prev, { op: "closeWindow", windowId });
        if (closeOwnerRef.current.activeWindowId === windowId) closeOwnerRef.current.onActiveWindowChange?.(collectWindowIds(next)[0] ?? null);
        return next;
      }),`, `      prepare(windowId) {
        const owner = layoutOwner.owner(windowId);
        if (!owner) return null;
        const captured = closeOwnerRef.current;
        return {
          owner,
          request: () => {
            const current = () => live && layoutOwner.owner(windowId) === owner;
            return current() ? captured.onWindowClose?.(windowId, current) : false;
          },
          commit: () => commitWindowClose(owner),
          notify(receipt) {
            try {
              captured.onWindowCloseCommitted?.(receipt);
            } finally {
              if (closeOwnerRef.current.activeWindowId === windowId && !layoutOwner.owner(windowId)) {
                const activeWindowId = collectWindowIds(layoutOwner.read())[0] ?? null;
                closeOwnerRef.current = { ...closeOwnerRef.current, activeWindowId };
                captured.onActiveWindowChange?.(activeWindowId);
              }
            }
          }
        };
      },`);
callbacks = replace(callbacks, 'if (closeAdmissionRef.current === admission) closeAdmissionRef.current = null; };\n  }, []);',
  'if (closeAdmissionRef.current === admission) closeAdmissionRef.current = null; };\n  }, [layoutOwner, commitWindowClose]);');
callbacks = replace(callbacks, '    const admission = createWindowCloseAdmissionV1({', '    let live = true;\n    const admission = createWindowCloseAdmissionV1({');
callbacks = replace(callbacks, 'return () => { admission.dispose();', 'return () => { live = false; admission.dispose();');
await save(callbacksFile, callbacks, callbacksPin);

const modeFile = "🟦️.tsx";
const modePin = "1aa322a7ca3f557a17eefc8c961344f0ea5c8744e5c76ed26d1c58ef4498905d";
let mode = await before(modeFile, modePin);
mode = 'import type { CanvasCloseReceipt } from "./🧭️mode-layout-state-and-sync/transactions.ts";\n' + mode;
mode = 'import type { WindowCloseRequestV1 } from "./🚪️close-admission/🟦️.ts";\n' + mode;
mode = replace(mode, '  onWindowClose?: (windowId: string) => boolean | void | Promise<boolean | void>;', `  onWindowClose?: (windowId: string) => boolean | void | Promise<boolean | void>;
  onWindowCloseCommitted?: (receipt: CanvasCloseReceipt<WindowLayoutNode>) => void;`);
mode = replace(mode, '  onWindowClose?: (windowId: string) => boolean | void | Promise<boolean | void>;', '  onWindowClose?: WindowCloseRequestV1;');
mode = replace(mode, 'onActiveWindowChange, onWindowClose, onWindowOpenInNewWindow', 'onActiveWindowChange, onWindowClose, onWindowCloseCommitted, onWindowOpenInNewWindow');
mode = replace(mode, 'stackDropElementsRef, setLayoutState, setMaximizedStackPath,', 'stackDropElementsRef, setLayoutState, layoutOwner, commitWindowClose, setMaximizedStackPath,');
mode = replace(mode, 'onActiveWindowChange, onWindowClose, setMaximizedStackPath, modeBodyRef', 'onActiveWindowChange, onWindowClose, onWindowCloseCommitted, layoutOwner, commitWindowClose, setMaximizedStackPath, modeBodyRef');
await save(modeFile, mode, modePin);

const shellDirectory = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖼️canvas-footer/🔸️canvas";
const shellFile = "🟦️.tsx";
const shellPin = "65e3a1901dade33feb714c6341ab9cb4fd598733949863d84a90ecfc211b53f9";
const shellInput = await readFile(join(root, shellDirectory, shellFile));
assert.equal(sha(shellInput), shellPin);
let shell = shellInput.toString("utf8");
shell = replace(shell, '{ useEffect, useMemo, useRef }', '{ useMemo, useRef }');
shell = replace(shell, '  const closingWindowIdsRef = useRef(new Set<string>());\n', '');
shell = replace(shell, `  useEffect(() => {
    const mounted = new Set(modeLayoutStacksV1(effectiveModeLayout).flatMap((stack) => [...stack.windowIds]));
    for (const id of closingWindowIdsRef.current) if (!mounted.has(id)) closingWindowIdsRef.current.delete(id);
  }, [effectiveModeLayout]);
`, '');
shell = replace(shell, '                closingWindowIdsRef.current.add(windowId);\n', '');
shell = replace(shell, '!closingWindowIdsRef.current.has(id) && mountedWindowIds.includes(id)', 'id !== windowId && mountedWindowIds.includes(id)');
shell = replace(shell, '              onWindowClose={async (windowId) => {', '              onWindowClose={async (windowId, isCurrent) => {');
shell = replace(shell, '                let accepted = false, retirement: ProgramRetirementLeaseV1 | null = null;', `                let handedOff = false, retirement: ProgramRetirementLeaseV1 | null = null;
                let finalizeProgram: (() => void) | undefined;
                const finish = () => {
                  try { retirement?.release(); }
                  finally { release(); }
                };`);
shell = replace(shell, '                try {\n                const closedSpawnedId', '                try {\n                if (!isCurrent()) return false;\n                const closedSpawnedId');
shell = replace(shell, '                  await noteShellCommand("shell.windowClose", shellLabelTextV1("ui.shellCommand.windowClose"), { windowId });', `                  if (!isCurrent()) return false;
                  await noteShellCommand("shell.windowClose", shellLabelTextV1("ui.shellCommand.windowClose"), { windowId });
                  if (!isCurrent()) return false;`);
const retiredStart = '                    updateSpacePanelFrom((latest) => {';
const retiredEnd = '                    for (const instance of closedInstances) writeUtilityRegister(instance.id, null, null);';
const retiredFrom = shell.indexOf(retiredStart), retiredTo = shell.indexOf(retiredEnd) + retiredEnd.length;
assert.ok(retiredFrom >= 0 && retiredTo > retiredFrom);
const retired = shell.slice(retiredFrom, retiredTo);
shell = replace(shell, retired, '                    finalizeProgram = () => {\n' + retired.split("\n").map(line => '  ' + line).join("\n") + '\n                    };');
const cleanupStart = '                clearPendingWorldProjection(windowId);';
const cleanupEnd = '                accepted = true;\n                return true;\n                } finally {\n                  retirement?.release();\n                  if (!accepted) closingWindowIdsRef.current.delete(windowId);\n                  release();\n                }';
const cleanupFrom = shell.indexOf(cleanupStart), cleanupTo = shell.indexOf(cleanupEnd);
assert.ok(cleanupFrom >= 0 && cleanupTo > cleanupFrom);
const cleanup = shell.slice(cleanupFrom, cleanupTo).split('                dispatch({\n                  type: "SET_SHELL_LAYOUT",')[0]!.trimEnd();
assert.ok(cleanup.includes('value: (current) => {'));
shell = replace(shell, shell.slice(cleanupFrom, cleanupTo + cleanupEnd.length), `                handedOff = true;
                return {
                  onCommitted(receipt: Readonly<{ layout: Parameters<typeof handleModeLayoutChange>[0] }>) {
                    try {
                      handleModeLayoutChange(receipt.layout);
                      finalizeProgram?.();
${cleanup.split("\n").map(line => '      ' + line).join("\n")}
                    } finally { finish(); }
                  },
                  onAbandoned() {
                    try { finalizeProgram?.(); }
                    finally { finish(); }
                  }
                };
                } finally {
                  if (!handedOff) finish();
                }`);
await save(shellFile, shell, shellPin, shellDirectory);

const receipt = JSON.stringify({schema:"semio.bim.source-layer-review/v1",changes:rows,native},null,2) + "\n";
await writeFile(join(out, "review.json"), receipt);
console.log(JSON.stringify({ reviewSha256: sha(receipt), paths: rows.length }));
