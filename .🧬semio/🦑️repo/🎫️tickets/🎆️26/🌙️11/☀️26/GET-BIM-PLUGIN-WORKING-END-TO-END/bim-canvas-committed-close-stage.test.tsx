import { expect, mock, test } from "bun:test";
import { readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { JSDOM } from "jsdom";
import React, { act } from "react";
import { createRoot } from "react-dom/client";
import { collectWindowIds, type WindowLayoutNode } from "@semio-tech/ui-layout";
import type { CanvasCloseReceipt } from "./bim-canvas-layout-transactions";

type Row = { path: string; before: string | null; after: string };
const stage = new URL("./🗑️generated/bim-shell-ordered-retirement-stage/", import.meta.url);
const receipt = readFileSync(new URL("review.json", stage));
const review = JSON.parse(receipt.toString("utf8")) as { changes: Row[]; native: string };
const base = readFileSync(new URL("../bim-candidate-source-1625.json", stage));
const { root: retained } = JSON.parse(base.toString("utf8"));
const sha = (bytes: Uint8Array) => Bun.SHA256.hash(bytes, "hex");
const rows = new Map(review.changes.map(row => [resolve(row.path), row]));
const statePath = [...rows.keys()].find(path => path.endsWith("🧭️mode-layout-state-and-sync/🟦️.tsx"))!;
const callbackPath = [...rows.keys()].find(path => path.endsWith("🖱️mode-drag-and-window-callbacks/🟦️.tsx"))!;
const stub = (from: string, path: string, exports: object) => mock.module(resolve(dirname(from), path), () => exports);
stub(statePath, "../../🔌️Ports/⚛️react/🟦️.ts", { reactHostPort: React });
stub(statePath, "../../🏷️Label/🟦️.tsx", { useUiTranslation: () => ({ t: (key: string) => key }) });
stub(statePath, "../../🐚️ShellScope/🟦️.tsx", { useShellKeydown: () => {}, useShellScopeOptional: () => null, NULL_SHELL_ROOT_REF: { current: null } });
const outsideProbe = () => { throw Error("Unexpected Canvas dependency in close probe"); };
stub(statePath, "../🗺️layout/🟦️.ts", { resolveModeLayout: (_windows: unknown, layout: WindowLayoutNode) => layout, applyModeSplitPercents: outsideProbe, modePathEquals: outsideProbe, modePathFromKey: outsideProbe, modePathKey: outsideProbe });
stub(callbackPath, "../../🌈️Surface/🟦️.tsx", { setSurfaceActiveRoot: () => {} });
stub(callbackPath, "../../../🔨️modules/🫳️pointer-drag/🟦️.tsx", { useDragEscape: () => {} });
stub(callbackPath, "../🎯️drop/🟦️.ts", { applyModeDrop: outsideProbe, computeModeDropZone: outsideProbe });
stub(callbackPath, "../🔗️join-corners/🟦️.ts", { applyAxisGroupLayoutDelta: outsideProbe, modeAxisGroupLayout: outsideProbe, readModeAxis: outsideProbe, readModeAxisPixelSize: outsideProbe, resolveJoinCornerPeerCrossAxes: outsideProbe, resolveJoinCornerResizeDeltas: outsideProbe, safePanelGroupSetLayout: outsideProbe });
stub(statePath, "../../🔍️WindowSearch/🟦️.tsx", { focusActiveSearchInput: outsideProbe, queryWindowSearchInput: outsideProbe, routeWindowSearchEscape: outsideProbe, routeWindowSearchKeydown: outsideProbe, routeWindowSearchSpace: outsideProbe });
Bun.plugin({ name: "exact staged Canvas owner", setup(builder) {
  builder.onResolve({ filter: /^\.\/transactions\.ts$/ }, args => {
    if (args.importer === statePath) return { path: resolve(dirname(statePath), "transactions.ts"), namespace: "canvas-stage" };
  });
  builder.onLoad({filter: /transactions\.ts$/, namespace: "canvas-stage"}, args => ({
    contents: readFileSync(new URL(rows.get(args.path)!.after, stage), "utf8"), loader: "ts",
  }));
  builder.onLoad({filter: /\.(ts|tsx)$/}, args => {
    const row = rows.get(args.path);
    if (row) return { contents: readFileSync(new URL(row.after, stage), "utf8"), loader: args.path.endsWith(".tsx") ? "tsx" : "ts" };
  });
} });
const { useModeLayoutState } = await import(statePath);
const { useModeWindowCallbacks } = await import(callbackPath);

test("the staged Canvas reports committed closes in StrictMode and refuses stale close attempts", async () => {
  expect(sha(receipt)).toBe("14855cec7098bd67293e3164b97479aa2702c4331f9913e15018ac3162690a83");
  expect(sha(base)).toBe(review.native);
  for (const row of review.changes) {
    expect(sha(readFileSync(new URL(row.after, stage)))).toBe(row.after);
    if (row.before) expect(sha(readFileSync(join(retained,row.path)))).toBe(row.before);
  }
  const dom = new JSDOM('<div id="root"></div>');
  const names = ["window", "document", "navigator", "Node", "HTMLElement", "IS_REACT_ACT_ENVIRONMENT"];
  const previous = names.map(name => Object.getOwnPropertyDescriptor(globalThis, name));
  names.forEach(name => Object.defineProperty(globalThis, name, { value: name === "IS_REACT_ACT_ENVIRONMENT" ? true : Reflect.get(dom.window, name), configurable: true, writable: true }));
  const dock = (...ids: string[]): WindowLayoutNode => ({
    kind: "stack", activeWindowId: ids[0] ?? null,
    children: ids.map(windowKindId => ({ kind: "window", windowKindId, corner: "topLeft" })),
  });
  const initial = dock("plan","sheet","model");
  const windows = ["plan", "sheet", "model"].map(id => ({ id }));
  const closed: CanvasCloseReceipt<WindowLayoutNode>[] = [];
  const alternate: CanvasCloseReceipt<WindowLayoutNode>[] = [];
  const activeChanges: Array<string | null> = [];
  const requests: string[] = [];
  let state!: ReturnType<typeof useModeLayoutState>;
  let controls!: ReturnType<typeof useModeWindowCallbacks>;
  type Decision = boolean | Readonly<{ onCommitted(receipt: CanvasCloseReceipt<WindowLayoutNode>): void; onAbandoned(): void }>;
  let decide: (id: string) => Decision | Promise<Decision> = () => true;
  const Probe = ({ second }: { second: boolean }) => {
    state = useModeLayoutState({ windows, layout: initial, activeWindowId: null });
    const onWindowClose = (id: string) => { requests.push(second ? "new:" + id : id); return decide(id); };
    controls = useModeWindowCallbacks({ ...state, activeWindowId: "plan", onWindowClose, onActiveWindowChange: value => activeChanges.push(value), onWindowCloseCommitted: value => (second ? alternate : closed).push(value) });
    return <main>{collectWindowIds(state.layoutState).map((id: string) => <span key={id}>{id}</span>)}</main>;
  };
  const element = document.getElementById("root")!;
  const root = createRoot(element);
  const render = (second: boolean) => root.render(<React.StrictMode><Probe second={second} /></React.StrictMode>);
  const ids = () => [...element.querySelectorAll("span")].map(node => node.textContent);
  try {
    await act(async () => render(false));
    const original = state.layoutOwner.owner("plan");
    const hold = Promise.withResolvers<boolean>();
    decide = () => hold.promise;
    await act(async () => {
      controls.closeWindow("plan");
      controls.closeWindow("plan");
      render(true);
    });
    expect(requests).toEqual(["plan"]);
    await act(async () => {
      state.setLayoutState(dock("sheet","model"));
      state.setLayoutState(initial);
      hold.resolve(true);
    });
    expect(state.layoutOwner.owner("plan")).not.toBe(original);
    expect(ids()).toEqual(["plan","sheet","model"]);
    expect(closed).toEqual([]);
    expect(alternate).toEqual([]);
    expect(activeChanges).toEqual([]);
    decide = () => false;
    await act(async () => controls.closeWindow("plan"));
    expect(alternate).toEqual([]);
    expect(ids()).toEqual(["plan","sheet","model"]);
    decide = () => true;
    await act(async () => {
      controls.closeWindow("plan");
      controls.closeWindow("sheet");
    });
    expect(alternate.map(value => [value.sequence,value.window.windowId,collectWindowIds(value.layout)]))
      .toEqual([[3,"plan",["sheet","model"]],[4,"sheet",["model"]]]);
    expect(activeChanges).toEqual(["sheet","model"]);
    expect(ids()).toEqual(["model"]);
    const last = Promise.withResolvers<boolean>();
    decide = () => last.promise;
    await act(async () => {
      controls.closeWindow("model");
      render(false);
    });
    await act(async () => { last.resolve(true); });
    expect(closed).toEqual([]);
    expect(alternate.map(value => value.window.windowId)).toEqual(["plan","sheet","model"]);
    expect(ids()).toEqual([]);
    await act(async () => { state.setLayoutState(dock("plan")); });
    const cleanup: unknown[] = [];
    const decision = {
      onCommitted: (receipt: CanvasCloseReceipt<WindowLayoutNode>) => cleanup.push(["commit",receipt.window.windowId,collectWindowIds(state.layoutOwner.read())]),
      onAbandoned: () => cleanup.push(["abandoned"]),
    };
    const stale = Promise.withResolvers<Decision>();
    decide = () => stale.promise;
    await act(async () => { controls.closeWindow("plan"); });
    await act(async () => {
      state.setLayoutState(dock());
      state.setLayoutState(dock("plan"));
      stale.resolve(decision);
    });
    expect(cleanup).toEqual([["abandoned"]]);
    expect(ids()).toEqual(["plan"]);
    decide = () => decision;
    await act(async () => controls.closeWindow("plan"));
    expect(cleanup).toEqual([["abandoned"],["commit","plan",[]]]);
    expect(ids()).toEqual([]);
  } finally {
    await act(async () => root.unmount());
    names.forEach((name, i) => { const descriptor = previous[i]; if (descriptor) Object.defineProperty(globalThis, name, descriptor); else Reflect.deleteProperty(globalThis, name); });
    dom.window.close();
  }
});
