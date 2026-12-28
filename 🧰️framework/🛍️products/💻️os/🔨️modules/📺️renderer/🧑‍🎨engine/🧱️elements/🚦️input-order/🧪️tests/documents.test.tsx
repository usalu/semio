/** 🪟️ A mounted shell owns the switch, library view, deferred input and camera reports of its editors. */
import { expect, test } from "bun:test";
import { act, fireEvent, render, within } from "@testing-library/react";
import isEqual from "lodash/isEqual";
import { collectTreeItems, collectTreeItemControls } from "../../🗣️Interpreter/🌳️tree-walk/🟦️.ts";
import { InteractionSelectionContextV1, useInteractionSelectionV1 } from "../../🗣️Interpreter/🗺️element-host-registry/🟦️.ts";
import { activeTableCellV1, tableCellPickV1 } from "../../🗣️Interpreter/📊️table-window/table-cell-pick.ts";
import addresses from "../../../../../../../../🔨️modules/🖱️ui/🧬️contract/📊️table-cell-pick/🧪️tests/🧫️fixtures/table-cell-pick.json";
import { tableWindowLayoutV1 } from "../../🗣️Interpreter/📊️table-window/🟦️.ts";
import bands from "../../🗣️Interpreter/🧪️tests/📊️table-picks/bands.json";
import historyRows from "./history-rows.json";
import { browserHistoryExclusionsV1, documentsForShellV1 } from "../../📚️DocumentLibrary/🪝️shell/🟦️.tsx";
import { documentActivityForRootV1 } from "../../📚️DocumentLibrary/🧭️session/🪟️activity/🟦️.ts";
import cases from "./documents.json";

for (const row of cases) test(`opening ${row.first} followed by ${row.second}`, () => {
  const roots = new Map([["one", {}], ["two", {}]]);
  const first = documentsForShellV1(roots.get(row.first)!);
  const second = documentsForShellV1(roots.get(row.second)!);
  expect(first === second).toBe(isEqual(row.first, row.second));
  const cameras: string[] = [];
  first.onCameraAskedV1(() => cameras.push("one"));
  second.onCameraAskedV1(() => cameras.push("two"));
  documentActivityForRootV1(roots.get(row.second)!).askCameraV1();
  expect(cameras).toEqual(row.events);
  const signs = first.renewSignsV1();
  expect(second.currentSignsV1() === signs).toBe(row.shared);
  const old = first.documentSwitchesV1.begin("A");
  const next = second.documentSwitchesV1.begin("B");
  expect(old.signal.aborted).toBe(row.shared);
  first.openingStateV1.begin();
  expect(second.openingStateV1.active()).toBe(row.shared);
  first.documentLibraryViewV1.show();
  expect(second.documentLibraryViewV1.snapshot().shown).toBe(row.shared);
  first.noteLoadedArchiveV1("draw:1", new Uint8Array([5]));
  expect(second.takesLoadedArchiveV1("draw:1", new Uint8Array([5]))).toBe(row.shared);
  expect(first.takesLoadedArchiveV1("draw:1", new Uint8Array([5]))).toBe(!row.shared);
  first.openingStateV1.end();
  old.end();
  next.end();
});

test("identically named documents have independent covers, cancellation and pending input", () => {
  const a = documentsForShellV1({});
  const b = documentsForShellV1({});
  const calls: string[] = [];
  const view = render(<>
    <div data-shell-id="a"><button>A</button><a.ShellDocumentSwitchCoverV1 locale="en" /></div>
    <div data-shell-id="b"><button>B</button><b.ShellDocumentSwitchCoverV1 locale="de" /></div>
  </>);
  const [left, right] = Array.from(view.container.children) as HTMLElement[];
  try {
    let first!: ReturnType<typeof a.documentSwitchesV1.begin>;
    act(() => { first = a.documentSwitchesV1.begin("draft"); });
    expect(within(left!).getByRole("button", { name:"Cancel opening" })).toBeDefined();
    expect(within(right!).queryByRole("progressbar")).toBeNull();
    act(() => { b.openingStateV1.begin(); });
    expect(b.openingStateV1.keep("setActiveTool", () => calls.push("B"), { program: "editor", windowId: null, currentProgram: () => "editor", windowIsCurrent: () => true })).toBe(true);
    fireEvent.click(within(left!).getByRole("button", { name:"Cancel opening" }));
    expect(first.signal.aborted).toBe(true);
    act(() => first.end());
    expect(calls).toEqual([]);
    expect(within(right!).getByRole("button", { name:"Öffnen abbrechen" })).toBeDefined();
    act(() => b.openingStateV1.end());
    expect(calls).toEqual(["B"]);
  } finally { view.unmount(); }
});

test("browser history exclusions apply only to the owning shell and include inline controls", () => {
  const keys = ["framework.history.checkin", "framework.history.commitCheckpoint", "undo"];
  const nodes = new Map(keys.map((key, id) => [id, { key, component: { type: id === 0 ? "treeItem" : "button" } }]));
  const state = { nodes } as unknown as Parameters<typeof collectTreeItems>[0];
  const ids = [...nodes.keys()] as unknown as Parameters<typeof collectTreeItems>[1];
  for (const row of historyRows) {
    const excluded = browserHistoryExclusionsV1(row.owner, row.flag, row.directory);
    expect(keys.filter(key => !excluded?.has(key))).toEqual(row.visible);
    expect([...collectTreeItems(state, ids, excluded).map(item => item.record.key), ...collectTreeItemControls(state, ids, excluded).map(item => item.key)]).toEqual(row.visible);
  }
});

test("cell addresses count UTF-8 bytes and preserve window and table identity", () => {
  for (const { id, ...address } of addresses.cases) {
    expect(id).toBe(`table-cell:${address.row}:${address.column}:${Buffer.byteLength(address.window)}:${Buffer.byteLength(address.table)}:${address.window}${address.table}${address.scope}`);
    expect(tableCellPickV1(id)).toEqual(address);
  }
  for (const law of addresses.selection) {
    const active = activeTableCellV1(law.ids, law.window);
    expect(isEqual(active?.id ?? null, law.active)).toBe(true);
  }
  for (const id of addresses.invalid) expect(tableCellPickV1(id)).toBeNull();
});

test("matching domains in adjacent editors observe only their own shell", () => {
  const port = (id: string) => {
    let ids = [id];
    const listeners = new Set<() => void>();
    return {
      subscribe(listener: () => void) { listeners.add(listener); return () => { listeners.delete(listener); }; },
      selection(domain: string) { return domain === "grid" ? ids : null; },
      choose(next: string) { ids = [next]; listeners.forEach(listener => listener()); },
      listeners,
    };
  };
  const a = port("left"), b = port("right");
  function Grid() { return <output>{useInteractionSelectionV1("grid")?.join(",")}</output>; }
  const view = render(<>
    <InteractionSelectionContextV1.Provider value={a}><Grid /><Grid /></InteractionSelectionContextV1.Provider>
    <InteractionSelectionContextV1.Provider value={b}><Grid /></InteractionSelectionContextV1.Provider>
  </>);
  try {
    act(() => b.choose("next"));
    expect(within(view.container).getAllByRole("status").map(el => el.textContent)).toEqual(["left", "left", "next"]);
  } finally { view.unmount(); }
  expect(a.listeners.size + b.listeners.size).toBe(0);
});

test("a streamed grid accepts only valid frozen bands and unsigned cell coordinates", () => {
  for (const { props, expected } of bands) {
    const { frozenRows, frozenColumns, keyboardEnd } = tableWindowLayoutV1(props, 3, 3);
    expect(isEqual([frozenRows, frozenColumns, keyboardEnd], expected)).toBe(true);
  }
});
