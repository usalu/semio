import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { JSDOM } from "jsdom";
import React, { act, useMemo } from "react";
import { createRoot } from "react-dom/client";
import ts from "typescript";
import { canvas2dFoldedLayersJson, canvas2dLayerRecords } from "@semio-tech/framework";
import { ContextMenuController, uiDataLabel } from "@semio-tech/ui-react";
import vectors from "./bim-plan-selection.vectors.json";

const ticket = dirname(fileURLToPath(import.meta.url));
const generated = join(ticket, String.fromCodePoint(0x1f5d1, 0xfe0f) + "generated");
const objectFor = (fragment: string, before: string) => {
  const rows = JSON.parse(readFileSync(join(ticket, fragment), "utf8"));
  const row = rows.find((entry: { before: string }) => entry.before === before);
  if (!row) throw Error("Missing escrow row");
  return readFileSync(join(generated, "sheet-objects", row.after), "utf8");
};
const host = objectFor("bim-plan-menu-fragment-0803.json", "4b76c1c94000097e61b3ac32fe52363cf793d85f9e4306f5b0c0337a984f72f5");
const nav = objectFor("bim-plan-selection-fragment-0752.json", "0de1724101574d53b71a1535ffe657a2565a94d07c9911f8b91fc1ff175f50ed");
function extract(source: string, name: string) {
  const tree = ts.createSourceFile("source.tsx", source, ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
  const fn = tree.statements.find(row => ts.isFunctionDeclaration(row) && row.name?.text === name);
  if (!fn) throw Error("Missing " + name);
  return new Function(new Bun.Transpiler({ loader: "tsx" }).transformSync(fn.getText(tree).replace(/^export /, "")) + ";return " + name)();
}
const project = extract(host, "canvasSelectionMenuItemsV1");
const selected = extract(nav, "canvasSelectedIdsV1");

test("successive local folded layers update only the open framework fit row", () => {
  expect(host).toContain("items={menuItems}");
  expect(host).toContain("[contextMenu, readLayers, scene?.layersJson]");
  const dom = new JSDOM("<!doctype html><div id='root'></div>");
  const priorWindow = globalThis.window, priorDocument = globalThis.document;
  const priorAct = (globalThis as any).IS_REACT_ACT_ENVIRONMENT;
  (globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;
  globalThis.window = dom.window as never; globalThis.document = dom.window.document;
  const guestAction = () => {}, fitAction = () => {};
  const guest = { id: "canvas.view.fit-selection", disabled: true, onSelect: guestAction };
  const fit = { id: "canvas.view.fit-selection", disabled: true, onSelect: fitAction };
  const items = [guest, { id: "guest.other" }, fit];
  const base = JSON.stringify([{ role: "meta", utility: "select" }]);
  const noSelection = canvas2dFoldedLayersJson(base, "[]");
  const withSelection = canvas2dFoldedLayersJson(base, JSON.stringify(vectors.layers.slice(1, 3)));
  let observed: any[] = [];
  function Menu({ layers }: { layers: string }) {
    const rows = useMemo(() => project(items, selected(canvas2dLayerRecords(layers)).size > 0), [layers]);
    observed = rows;
    return <div role="menu"><button data-fit="" disabled={rows.at(-1).disabled}>Fit selection</button></div>;
  }
  const root = createRoot(dom.window.document.getElementById("root")!);
  try {
    act(() => root.render(<Menu layers={noSelection} />));
    expect(dom.window.document.querySelector("[role=menu]")).not.toBeNull();
    expect((dom.window.document.querySelector("[data-fit]") as HTMLButtonElement).disabled).toBe(true);
    expect(observed[0]).toBe(guest);
    act(() => root.render(<Menu layers={withSelection} />));
    expect(dom.window.document.querySelector("[role=menu]")).not.toBeNull();
    expect((dom.window.document.querySelector("[data-fit]") as HTMLButtonElement).disabled).toBe(false);
    expect(observed[0]).toBe(guest);
    expect(observed.at(-1).onSelect).toBe(fitAction);
    expect(items.at(-1)!.disabled).toBe(true);
    const otherOwner = project(items, selected(canvas2dLayerRecords(noSelection)).size > 0);
    expect(otherOwner.at(-1).disabled).toBe(true);
    expect(observed.at(-1).disabled).toBe(false);
    act(() => root.render(<Menu layers={noSelection} />));
    expect((dom.window.document.querySelector("[data-fit]") as HTMLButtonElement).disabled).toBe(true);
    expect(project([{ id: "unrelated" }], true)).toEqual([{ id: "unrelated" }]);
  } finally { act(() => root.unmount()); globalThis.window = priorWindow; globalThis.document = priorDocument; (globalThis as any).IS_REACT_ACT_ENVIRONMENT = priorAct; dom.window.close(); }
});


test("real menu retains keyboard focus and owner actions through folded scene refresh", () => {
  const dom = new JSDOM("<!doctype html><div id=root></div>");
  const names = ["window", "document", "HTMLElement", "Element", "Event", "Node", "MutationObserver", "IS_REACT_ACT_ENVIRONMENT"] as const;
  const globals = globalThis as any;
  const saved = names.map(name => globals[name]);
  for (const name of names.slice(0, -1)) globals[name] = (dom.window as any)[name];
  globals.IS_REACT_ACT_ENVIRONMENT = true;
  const calls: string[] = [];
  const guestAction = () => calls.push("owner.guest");
  const fitAction = () => calls.push("owner.fit");
  const items = [{ id: "guest", label: uiDataLabel("Guest"), onSelect: guestAction }, { id: "canvas.view.fit-selection", label: uiDataLabel("Fit"), disabled: true, onSelect: fitAction }];
  const empty = canvas2dFoldedLayersJson("[]", "[]");
  const populated = canvas2dFoldedLayersJson("[]", JSON.stringify(vectors.layers.slice(1, 3)));
  const root = createRoot(dom.window.document.getElementById("root")!);
  function Menu({ layers }: { layers: string }) {
    const rows = useMemo(() => project(items, selected(canvas2dLayerRecords(layers)).size > 0), [layers]);
    return <ContextMenuController open position={{ x: 10, y: 10 }} items={rows} title={uiDataLabel("Actions")} onOpenChange={() => {}} closeOnSelect={false} />;
  }
  const key = (key: string) => act(() => dom.window.document.activeElement!.dispatchEvent(new dom.window.KeyboardEvent("keydown", { key, bubbles: true })));
  try {
    act(() => root.render(<Menu layers={empty} />));
    key("Home");
    const guest = dom.window.document.activeElement;
    expect(guest?.id).toBe("guest");
    act(() => root.render(<Menu layers={populated} />));
    expect(dom.window.document.activeElement).toBe(guest);
    key("Enter");
    key("End");
    expect(dom.window.document.activeElement?.id).toBe("canvas.view.fit-selection");
    key("Enter");
    expect(calls).toEqual(["owner.guest", "owner.fit"]);
    expect(dom.window.document.querySelector("[role=menu]")).not.toBeNull();
  } finally {
    act(() => root.unmount());
    names.forEach((name, index) => globals[name] = saved[index]);
    dom.window.close();
  }
});
