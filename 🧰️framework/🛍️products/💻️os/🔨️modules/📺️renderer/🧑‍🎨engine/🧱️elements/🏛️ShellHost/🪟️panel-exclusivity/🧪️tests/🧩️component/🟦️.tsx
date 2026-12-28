import * as React from "react";
import { afterEach, beforeAll, describe, expect, it } from "vitest";
import { act, cleanup, fireEvent, render } from "@testing-library/react";
import { ANCHORS, Panel, singleTreeLeaf, type Anchor, type PanelTabNode } from "@semio-tech/ui-react";
import { resolveUpdatable } from "../../../../🐚️Shell/🗃️state-shapes/🟦️.ts";
import type { ShellAction } from "../../../../🐚️Shell/🎛️shell-actions/🟦️.ts";
import { measureOpenPanelWidthsV1, useExclusivePanelDispatchV1 } from "../../🟦️.ts";

import { registerShellActivityRoot } from "../../../../../../../../../../🔨️modules/🖱️ui/🧱️elements/🐚️ShellScope/🟦️.tsx";

const widthsPx: Partial<Record<Anchor, number>> = { "bottom-right": 321, "bottom-middle": 512, "bottom-left": 200 };
const hostWidthPx = 1024;

beforeAll(() => {
  HTMLElement.prototype.scrollIntoView = () => undefined;
  HTMLElement.prototype.getBoundingClientRect = function (this: HTMLElement) {
    const anchor = this.dataset.anchor as Anchor | undefined;
    const width = this.dataset.slot === "panel" && anchor ? (widthsPx[anchor] ?? 0) : this.dataset.shell === "true" ? hostWidthPx : 0;
    const left = anchor?.endsWith("right") ? hostWidthPx - width : anchor?.endsWith("middle") ? (hostWidthPx - width) / 2 : 0;
    return { left, right: left + width, top: 0, bottom: 0, width, height: 0, x: left, y: 0, toJSON: () => ({}) };
  };
});
afterEach(cleanup);

const Stub = (): null => null;
const tab = (id: string, name: string): PanelTabNode => ({ kind: "branch", id, icon: Stub, name, children: [singleTreeLeaf({ id: `${id}.leaf`, icon: Stub, name, tree: { sections: [{ id: `${id}.s`, label: name, defaultOpen: true, items: [{ id: `${id}.i`, label: name }] }] } })] });
const footer: Partial<Record<Anchor, PanelTabNode>> = { "bottom-right": tab("history", "History"), "bottom-middle": tab("command", "Command"), "bottom-left": tab("tool", "Tool") };

type Panels = Record<Anchor, { visible: boolean; size: number; path: readonly string[] }>;
const initial = (): Panels => Object.fromEntries<Panels[Anchor]>(ANCHORS.map((anchor) => [anchor, { visible: false, size: 280, path: [] }])) as Panels;
const reduce = (state: Panels, action: ShellAction): Panels => {
  if (action.type === "SET_PANEL_VISIBLE") return { ...state, [action.anchor]: { ...state[action.anchor], visible: resolveUpdatable(action.value, state[action.anchor].visible) } };
  if (action.type === "SET_PANEL_PATH") return { ...state, [action.anchor]: { ...state[action.anchor], path: resolveUpdatable(action.value, state[action.anchor].path) } };
  return state;
};

const Footer: React.FC<{ readonly selectionPending?: boolean }> = ({ selectionPending = false }) => {
  const [panels, raw] = React.useReducer(reduce, undefined, initial);
  const shell = React.useRef<HTMLDivElement>(null);
  const dispatch = useExclusivePanelDispatchV1(raw as React.Dispatch<ShellAction>, panels, () => shell.current, () => selectionPending);
  return (
    <div ref={shell} data-shell="true" className="semio-scope">
      {(Object.keys(footer) as Anchor[]).map((anchor) => (
        <Panel key={anchor} anchor={anchor} tabs={[footer[anchor]!]} visible={panels[anchor].visible} size={panels[anchor].size}
          onVisibleChange={(value) => dispatch({ type: "SET_PANEL_VISIBLE", anchor, value })}
          activeTabPath={panels[anchor].path} onActiveTabPathChange={(path) => dispatch({ type: "SET_PANEL_PATH", anchor, value: path })} />
      ))}
    </div>
  );
};

const openPanels = (container: HTMLElement) => [...container.querySelectorAll<HTMLElement>('[data-slot="panel"][data-panel-visible="true"]')].map((element) => element.dataset.anchor).sort();
const chip = (container: HTMLElement, id: string) => container.querySelector<HTMLElement>(`button[id="${id}"]`)!;

describe("footer panel exclusivity through the real chip open path", () => {
  it("excludes nested panels from available width and exclusivity calculations", () => {
    const { container } = render(<div data-shell="true"><div data-slot="panel" data-anchor="bottom-left" data-panel-visible="true" />
      <div data-shell="true"><div data-slot="panel" data-anchor="bottom-right" data-panel-visible="true" /></div>
    </div>);
    const [outer, nested] = Array.from(container.querySelectorAll<HTMLElement>("[data-shell]"));
    const release = [outer!, nested!].map(registerShellActivityRoot);
    try {
      expect(measureOpenPanelWidthsV1(outer!)).toEqual({ "bottom-left": 200 });
      expect(measureOpenPanelWidthsV1(nested!)).toEqual({ "bottom-right": 321 });
    } finally {
      release.forEach(dispose => dispose());
    }
  });

  it("prefers the addressed editor over a sibling that was active earlier", () => {
    const { container } = render(<><Footer /><Footer /></>);
    const [left, right] = Array.from(container.querySelectorAll<HTMLElement>("[data-shell]"));
    const release = [left!, right!].map(registerShellActivityRoot);
    try {
      fireEvent.click(chip(left!, "tool"));
      fireEvent.click(chip(right!, "history"));
      fireEvent.focusIn(left!);
      fireEvent.keyDown(right!, { key: "Escape" });
      expect([openPanels(left!), openPanels(right!)]).toEqual([["bottom-left"], []]);
    } finally {
      release.forEach(dispose => dispose());
    }
  });

  it("closes History when the content-sized Command panel opens over it", () => {
    const { container } = render(<Footer />);
    act(() => { fireEvent.click(chip(container, "history")); });
    expect(openPanels(container)).toEqual(["bottom-right"]);
    act(() => { fireEvent.click(chip(container, "command")); });
    expect(openPanels(container)).toEqual(["bottom-middle"]);
  });

  it("keeps side by side panels open together", () => {
    const { container } = render(<Footer />);
    act(() => { fireEvent.click(chip(container, "tool")); });
    act(() => { fireEvent.click(chip(container, "history")); });
    expect(openPanels(container)).toEqual(["bottom-left", "bottom-right"]);
  });

  it("closes the topmost panel on Escape, even when a global binding prevents the key", () => {
    const binding = (event: KeyboardEvent) => event.preventDefault();
    document.addEventListener("keydown", binding);
    try {
      const { container } = render(<Footer />);
      act(() => { fireEvent.click(chip(container, "tool")); });
      act(() => { fireEvent.click(chip(container, "history")); });
      act(() => { fireEvent.keyDown(container.querySelector("[data-slot=panel][data-anchor=bottom-right]")!, { key: "Escape" }); });
      expect(openPanels(container)).toEqual(["bottom-left"]);
      act(() => { fireEvent.keyDown(container.firstElementChild!, { key: "Escape" }); });
      expect(openPanels(container)).toEqual([]);
    } finally { document.removeEventListener("keydown", binding); }
  });

  it("leaves the panels open on Escape while a selection is pending, so Escape clears the selection first", () => {
    const { container } = render(<Footer selectionPending />);
    act(() => { fireEvent.click(chip(container, "tool")); });
    act(() => { fireEvent.keyDown(container.firstElementChild!, { key: "Escape" }); });
    expect(openPanels(container)).toEqual(["bottom-left"]);
  });
});
