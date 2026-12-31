// @vitest-environment jsdom
/** ✏️ The React half of the `focusRowControl` law. `F2` on a focused tree row moves the keyboard into the first editable cell of that row, a row without one is refused politely in both languages, and the cell answers the shared typing law: Escape shows the committed value again, Enter commits.
 *
 * 🧫️ Read from `🐚️Shell/🧪️tests/🧫️fixtures/🎯️focus-row-control/🔣️.json` — the SAME file the wgpu laws read (`🔬️wgpu-shell-chrome-parity/🎯️focus-row-control/🦀️.rs` and the retained-canvas cell law of `🖱️ui`), so the rule, the key and the texts cannot drift between the implementations. The browser's own focus model (jsdom `document.activeElement`) judges where the focus landed. */
import { describe, expect, it } from "vitest";
import { captureWindowMountV1 } from "../../🧱️elements/🏛️ShellHost/⌨️window-scope/mount.ts";
import { handleFocusRowControlAction } from "../../🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🎯️focus-row-control/🟦️.ts";
import scopeFixture from "./scope.json" with { type: "json" };
import { FOCUS_ROW_CONTROL_ACTION_ID, FOCUS_ROW_CONTROL_ARG_ROW, FOCUS_ROW_CONTROL_EDITABLE_KINDS, FOCUS_ROW_CONTROL_KEY, type ShellLocale } from "@semio-tech/framework";
import { focusedRowKeyV1, focusRowControlArgsV1, focusRowControlRefusalV1, focusRowControlV1, isFocusRowControlKeyV1, planRowControlFocusV1, rowControlKindOfElementV1, rowKeyOfDomIdV1, rowControlOriginWindowV1 } from "../../🧱️elements/🏛️ShellHost/🎯️focus-row-control/🟦️.ts";
import fixture from "../../🧱️elements/🐚️Shell/🧪️tests/🧫️fixtures/🎯️focus-row-control/🔣️.json" with { type: "json" };

const ROW_ID = "table.marker.m0";
const row = (inner: string): string => `<div role="tree"><div role="treeitem" tabindex="0" id="surface/${ROW_ID}">${inner}</div></div>`;

describe("✏️ focusRowControl", () => {
  it("shares its action, argument, key and editable kinds with the Rust shell", () => {
    expect(fixture.action).toBe(FOCUS_ROW_CONTROL_ACTION_ID);
    expect(fixture.argument).toBe(FOCUS_ROW_CONTROL_ARG_ROW);
    expect(fixture.key).toBe(FOCUS_ROW_CONTROL_KEY);
    expect(fixture.editableKinds).toEqual([...FOCUS_ROW_CONTROL_EDITABLE_KINDS]);
    expect(focusRowControlArgsV1({ [FOCUS_ROW_CONTROL_ARG_ROW]: ROW_ID })).toBe(ROW_ID);
    expect(focusRowControlArgsV1({})).toBeNull();
    expect(focusRowControlArgsV1(undefined)).toBeNull();
    expect(rowKeyOfDomIdV1(`surface/${ROW_ID}`)).toBe(ROW_ID);
  });

  for (const planRow of fixture.plans) {
    it(`plans: ${planRow.id}`, () => {
      expect(planRowControlFocusV1(planRow.controls)).toBe(planRow.target);
    });
  }

  it("raises the verb only for a bare F2", () => {
    const key = (init: Partial<KeyboardEventInit> & { key: string }) => new KeyboardEvent("keydown", init);
    expect(isFocusRowControlKeyV1(key({ key: "F2" }))).toBe(true);
    for (const modified of [{ ctrlKey: true }, { metaKey: true }, { altKey: true }, { shiftKey: true }]) expect(isFocusRowControlKeyV1(key({ key: "F2", ...modified }))).toBe(false);
    expect(isFocusRowControlKeyV1(key({ key: "F3" }))).toBe(false);
  });

  it("names the kind of every DOM control like the retained document does", () => {
    document.body.innerHTML = `<input id="t"><input id="n" type="number"><input id="d" type="date"><input id="c" type="color"><input id="f" type="file"><input id="k" type="checkbox"><textarea id="a"></textarea><select id="s"></select><button id="b"></button>`;
    const kinds = Object.fromEntries(["t", "n", "d", "c", "f", "k", "a", "s", "b"].map((id) => [id, rowControlKindOfElementV1(document.getElementById(id)!)]));
    expect(kinds).toEqual({ t: "text", n: "number", d: "date", c: "color", f: "file", k: "toggle", a: "longText", s: "select", b: "button" });
  });

  for (const origin of fixture.focusOrigins) {
    it(`F2 origin: ${origin.id}`, () => {
      document.body.innerHTML = row(`<span>Marker</span><input id="cell" type="text" value="350 cm">`);
      const focused = origin.focus === "row" ? document.querySelector('[role="treeitem"]') : origin.focus === "cell" ? document.getElementById("cell") : document.body;
      expect(focusedRowKeyV1(focused)).toBe(origin.rowId);
    });
  }

  it("focuses the first editable cell of the row and selects its text so typing replaces it", () => {
    document.body.innerHTML = row(`<button id="label">Marker</button><input id="locked" type="text" disabled><input id="cell" type="text" value="350 cm"><input id="second" type="number">`);
    const target = focusRowControlV1(document, ROW_ID);
    expect(target?.id).toBe("cell");
    expect(document.activeElement?.id).toBe("cell");
    const cell = document.getElementById("cell") as HTMLInputElement;
    expect([cell.selectionStart, cell.selectionEnd]).toEqual([0, "350 cm".length]);
  });

  it("leaves the cells of a nested row to that row", () => {
    document.body.innerHTML = row(`<span>Outer</span><div role="treeitem" id="surface/inner"><input id="inner-cell" type="text"></div>`);
    expect(focusRowControlV1(document, ROW_ID)).toBeNull();
    expect(focusRowControlV1(document, "inner")?.id).toBe("inner-cell");
  });

  it("refuses a row nobody presents and a row without an editable cell", () => {
    document.body.innerHTML = row(`<input type="color"><input type="checkbox">`);
    expect(focusRowControlV1(document, ROW_ID)).toBeNull();
    expect(focusRowControlV1(document, "elsewhere")).toBeNull();
  });

  for (const announcement of fixture.announcements) {
    it(`announces the refusal in ${announcement.locale}`, () => {
      expect(focusRowControlRefusalV1(announcement.locale as ShellLocale)).toEqual({ text: announcement.message, severity: announcement.severity, code: announcement.code });
    });
  }
});

describe("captured window row focus", () => {
  for (const vector of scopeFixture.cases) {
    it(vector.id, () => {
      const stack = (id: string, active: boolean) => `<section data-slot="mode-dock-stack"><div data-slot="mode-dock-tab" data-window-id="${id}" ${active ? 'data-stack-active="true"' : ""}><button role="tab"></button></div><div role="tabpanel" data-dock-window-host><div role="treeitem" id="surface/${scopeFixture.row}"><input id="${id}-cell"></div></div></section>`;
      document.body.innerHTML = `<main id="other">${stack("outside", true)}</main><main id="shell">${stack("left", true)}${stack("right", vector.active)}</main>`;
      const shell = document.getElementById("shell")!;
      const calls: string[] = [];
      const core = { scope: { rootRef: { current: shell } }, uiLocaleRef: { current: "en" }, showTransientNoticeRef: { current: () => {} } } as unknown as Parameters<typeof handleFocusRowControlAction>[0]["core"];
      const mount = vector.windowId === null ? null : Symbol("mount");
      const mounts = new Map<string, symbol>();
      if (vector.windowId !== null && mount !== null) mounts.set(vector.windowId, mount);
      const windowIsCurrent = captureWindowMountV1(() => mounts, vector.windowId, mount);
      if (!vector.current && vector.windowId !== null) mounts.set(vector.windowId, Symbol("replacement"));
      const action = { controllerId: "c", action: FOCUS_ROW_CONTROL_ACTION_ID, args: { [FOCUS_ROW_CONTROL_ARG_ROW]: scopeFixture.row }, shortcutWindow: { id: vector.windowId, mount } };
      handleFocusRowControlAction({ action, core, windowIsCurrent, refuse: ((reason: string) => { calls.push(reason); return {} }) as never, applied: (() => { calls.push("applied"); return {} }) as never });
      expect(document.activeElement?.id || null).toBe(vector.expected);
      expect(calls[0]).toBe(vector.expected === null ? (vector.current ? "not-applied" : "owner-mismatch") : "applied");
    });
  }
  it("keeps a shell panel row and a retired captured row distinct from duplicate editor rows", () => {
    document.body.innerHTML = `<main id="shell" data-shell-id="outer"><div data-slot="mode-dock-stack"><div data-slot="mode-dock-tab" data-window-id="editor" data-stack-active="true"></div><div role="tabpanel" data-dock-window-host><section data-shell-id="inner"><div role="treeitem" id="embedded/${scopeFixture.row}"><input id="embedded-cell"></div></section><div role="treeitem" id="editor/${scopeFixture.row}"><input id="editor-cell"></div></div></div><div role="treeitem" id="panel/${scopeFixture.row}"><input id="panel-cell"></div></main>`;
    const shell = document.getElementById("shell")!, editor = document.querySelector<HTMLElement>('[id^="editor/"]')!, panel = document.querySelector<HTMLElement>('[id^="panel/"]')!;
    const embedded = shell.querySelector<HTMLElement>('[id^="embedded/"]')!;
    expect(rowControlOriginWindowV1(editor)).toBe("editor");
    expect(rowControlOriginWindowV1(panel)).toBeNull();
    expect(rowControlOriginWindowV1(embedded)).toBeNull();
    const core = { scope: { rootRef: { current: shell } }, uiLocaleRef: { current: "en" }, showTransientNoticeRef: { current: () => {} } } as unknown as Parameters<typeof handleFocusRowControlAction>[0]["core"];
    const send = (origin: HTMLElement, windowId: string | null) => {
      const results: string[] = [];
      const action = { controllerId: "c", action: FOCUS_ROW_CONTROL_ACTION_ID, args: { [FOCUS_ROW_CONTROL_ARG_ROW]: scopeFixture.row }, shortcutWindow: { id: windowId, mount: windowId === null ? null : Symbol("mount") }, shortcutRow: origin };
      handleFocusRowControlAction({ action, core, windowIsCurrent: () => true, refuse: ((reason: string) => { results.push(reason); return {} }) as never, applied: (() => { results.push("applied"); return {} }) as never });
      return results[0];
    };
    expect(send(embedded, "editor")).toBe("not-applied");
    expect(document.activeElement?.id).not.toBe("embedded-cell");
    expect(send(panel, null)).toBe("applied");
    expect(document.activeElement?.id).toBe("panel-cell");
    panel.remove();
    expect(send(panel, null)).toBe("not-applied");
    expect(document.activeElement?.id).not.toBe("editor-cell");
  });

  it("uses the actual mounted Mode dock structure for duplicate editor rows", async () => {
    const previousObserver = globalThis.ResizeObserver;
    if (!previousObserver) globalThis.ResizeObserver = class { observe() {} unobserve() {} disconnect() {} } as typeof ResizeObserver;
    const React = await import("react");
    const { render, cleanup } = await import("@testing-library/react/pure");
    const { Mode, uiDataLabel } = await import("@semio-tech/ui-react");
    const body = (id: string) => React.createElement("div", { role: "treeitem", id: `surface/${scopeFixture.row}`, tabIndex: 0 }, React.createElement("input", { id: `${id}-real-cell` }));
    const layout = { kind: "split" as const, axis: "horizontal" as const, children: ["left", "right"].map((id) => ({ kind: "stack" as const, children: [{ kind: "window" as const, windowKindId: id }], activeWindowId: id })) };
    const view = render(React.createElement(Mode, { windows: ["left", "right"].map((id) => ({ id, title: uiDataLabel(id), iconId: "app-window" as const, children: body(id) })), layout, activeWindowId: "left", onActiveWindowChange: () => {} }));
    try {
      const row = view.container.querySelector<HTMLElement>("#right-real-cell")!.closest<HTMLElement>('[role="treeitem"]')!;
      expect(rowControlOriginWindowV1(row)).toBe("right");
      const core = { scope: { rootRef: { current: view.container } }, uiLocaleRef: { current: "en" }, showTransientNoticeRef: { current: () => {} } } as unknown as Parameters<typeof handleFocusRowControlAction>[0]["core"];
      const action = { controllerId: "c", action: FOCUS_ROW_CONTROL_ACTION_ID, args: { [FOCUS_ROW_CONTROL_ARG_ROW]: scopeFixture.row }, shortcutWindow: { id: "right", mount: Symbol("right") }, shortcutRow: row };
      handleFocusRowControlAction({ action, core, windowIsCurrent: () => true, refuse: (() => { throw Error("focus refused") }) as never, applied: (() => ({})) as never });
      expect(document.activeElement?.id).toBe("right-real-cell");
    } finally { cleanup(); globalThis.ResizeObserver = previousObserver; }
  });

});
