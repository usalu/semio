// #region 🔌️Adapters
import { act, fireEvent, render, within } from "@testing-library/react";
import * as React from "react";
import { describe, expect, it, vi } from "vitest";
import { Window, WindowToolBand } from "../../🟦️.tsx";
import { uiDataLabel } from "../../../🎗️UiLabel/🟦️.tsx";
import errorCases from "../🧫️fixtures/error-layout.json";
import chromeStacking from "../🧫️fixtures/🪜️chrome-stacking.json";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import Ajv from "ajv";
import { Mode } from "../../../🎨️Canvas/🟦️.tsx";
import { UiI18nProvider, createShellI18nInstance, disposeShellI18nInstance } from "@semio-tech/ui-react/source";
import dockNames from "../../../../🧪️tests/🧫️fixtures/🪟️dock-accessible-names/🔣️.json";
import Ajv2020 from "ajv/dist/2020.js";
import searchRouting from "../🧫️fixtures/🔎️search-fold-routing/🔣️.json";
import paneFolds from "../🧫️fixtures/🔀️pane-fold-independence/🔣️.json";
import paneExclusive from "../🧫️fixtures/🔀️pane-fold-exclusive/🔣️.json";
import { UiMobileProvider } from "../../../../🔨️modules/📱️ui-mobile-context/🟦️.tsx";
import { createMemoryStoragePort } from "../../../../🔨️modules/🗄️storage-port/🟦️.ts";
import { ShellScopeProvider, createShellScope, useShellKeydown } from "../../../🐚️ShellScope/🟦️.tsx";
import paneGeometry from "../🧫️fixtures/🪟️pane-geometry.json";
import mobileSearchClearance from "../🧫️fixtures/mobile-search-clearance.json";
import paneEdges from "../🧫️fixtures/pane-edges.json";
import ownership from "../../../🔍️WindowSearch/🧪️tests/🧩️component/ownership.json";
import typedKeys from "../🧫️fixtures/⌨️typed-keys/🔣️.json";
import { engagementKeySurface, routeEngagementKey } from "../../../🔍️WindowSearch/🟦️.tsx";
import toolSteps from "../🧫️fixtures/🪜️tool-step/🔣️.json";
import { Pane } from "../../../📌️WindowPane/🟦️.tsx";
import { type Anchor } from "../../../../🔨️modules/⚓️panel-anchor/🟦️.ts";
import Decimal from "decimal.js";
import { WindowChrome } from "../../../🗂️WindowChrome/🟦️.tsx";
import windowActionsSearchPanes from "../../../../../../🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/🧫️fixtures/🎬️window-actions-search-panes/🔣️.json";
// #endregion 🔌️Adapters

it("keeps typed-ahead focus with the window that is still active when its line unfolds", () => {
  const root = document.createElement("div");
  document.body.append(root);
  const scope = createShellScope({ shellId: "switch", storage: createMemoryStoragePort(), initialLocale: "en" });
  scope.rootRef.current = root;
  const draw = vi.fn(), inspect = vi.fn();
  const windows = (first: boolean) => <ShellScopeProvider scope={scope}>
    <Window id="draw" active={first} search={{ input: { id: "draw", onChange: draw } }}><button data-testid="draw" /></Window>
    <Window id="inspect" active={!first} search={{ input: { id: "inspect", onChange: inspect } }}><button data-testid="inspect" /></Window>
  </ShellScopeProvider>;
  const view = render(windows(true), { container: root });
  vi.useFakeTimers();
  try {
    const a = view.getByTestId("draw"), b = view.getByTestId("inspect");
    a.focus();
    fireEvent.keyDown(a, { key: ownership.key });
    expect(draw.mock.calls).toEqual([[ownership.key]]);
    view.rerender(windows(false));
    b.focus();
    act(() => void vi.runAllTimers());
    expect(document.activeElement).toBe(b);
    expect(inspect.mock.calls).toEqual([]);
    view.rerender(windows(true));
    expect(a.closest('[data-slot="window"]')!.querySelector('[data-slot="search"] input')).toBeNull();
  } finally {
    vi.useRealTimers();
    view.unmount();
    root.remove();
  }
});

it("searches with a typed letter only where no field takes it, and moves the focus there only after the key has landed", () => {
  const markup: Record<string, React.ReactElement> = { button: <button type="button" data-testid="target">Row</button>, panel: <div data-slot="panel"><button type="button" data-testid="target">Row</button></div>, sheet: <div data-slot="mobile-panel-content"><button type="button" data-testid="target">Row</button></div>, text: <input type="text" data-testid="target" />, number: <input type="number" data-testid="target" />, textarea: <textarea data-testid="target" />, editable: <div contentEditable suppressContentEditableWarning tabIndex={0} data-testid="target" ref={(node) => { if (node) Object.defineProperty(node, "isContentEditable", { configurable: true, value: true }); }} /> };
  for (const locale of typedKeys.locales) for (const entry of typedKeys.targets) {
    const root = document.createElement("div"), app = document.createElement("div"), portal = document.createElement("div");
    root.append(app, portal);
    document.body.append(root);
    const scope = createShellScope({ shellId: "typed-" + locale.locale + "-" + entry.markup, storage: createMemoryStoragePort(), initialLocale: locale.locale as "en" | "de" });
    scope.rootRef.current = root;
    scope.portalLayerRef.current = portal;
    const published = vi.fn();
    const view = render(<ShellScopeProvider scope={scope}><Window id="typed-window" active search={{ input: { placeholder: uiDataLabel(locale.placeholder), onChange: published } }}>{markup[entry.markup]}</Window></ShellScopeProvider>, { container: app });
    try {
      const target = view.getByTestId("target");
      vi.useFakeTimers();
      target.focus();
      fireEvent.keyDown(target, { key: "F" });
      expect(document.activeElement, locale.locale + ": " + entry.name).toBe(target);
      act(() => void vi.runAllTimers());
      const searched = view.queryByPlaceholderText(locale.placeholder) as HTMLInputElement | null;
      expect([searched?.value ?? null, searched !== null && document.activeElement === searched], locale.locale + ": " + entry.name).toEqual(entry.searches ? ["F", true] : [null, false]);
      expect(published.mock.calls, locale.locale + ": " + entry.name).toEqual(entry.searches ? [["F"]] : []);
    } finally {
      vi.useRealTimers();
      view.unmount();
      root.remove();
    }
  }
});

it("lets a keyed tool's option keys act from a panel without opening the typed line", () => {
  const view = render(<div data-slot="panel"><button type="button" data-testid="row">Row</button></div>);
  const published = vi.fn(), picked = vi.fn();
  const row = view.getByTestId("row");
  const search = { sessionActive: true, input: { onChange: published }, possibles: [{ id: "round", label: "Round", shortcut: "r", onSelect: picked }] };
  const press = (key: string) => routeEngagementKey(search, { key, ctrlKey: false, metaKey: false, altKey: false, shiftKey: false, defaultPrevented: false, isComposing: false, target: row });
  expect(engagementKeySurface(row)).toBe("control");
  expect([press("5"), press("x")]).toEqual([null, null]);
  expect(published).not.toHaveBeenCalled();
  expect([press("r")?.kind, picked.mock.calls.length]).toEqual(["select", 1]);
  view.unmount();
});

it("leaves a letter alone that a shortcut takes, although the shortcut subscribed after the window", () => {
  const root = document.createElement("div");
  document.body.append(root);
  const scope = createShellScope({ shellId: "typed-shortcut", storage: createMemoryStoragePort(), initialLocale: "en" });
  scope.rootRef.current = root;
  const published = vi.fn(), taken = vi.fn((event: KeyboardEvent) => event.preventDefault());
  function Shortcut() {
    useShellKeydown(scope.rootRef, taken);
    return null;
  }
  const scene = (bound: boolean) => <ShellScopeProvider scope={scope}><Window id="shortcut-window" active search={{ input: { placeholder: uiDataLabel("Search"), onChange: published } }}><button type="button">Canvas</button></Window>{bound && <Shortcut />}</ShellScopeProvider>;
  const view = render(scene(false), { container: root });
  view.rerender(scene(true));
  vi.useFakeTimers();
  try {
    fireEvent.keyDown(view.getByRole("button", { name: "Canvas" }), { key: "r" });
    act(() => void vi.runAllTimers());
    expect(taken).toHaveBeenCalledTimes(1);
    expect(view.queryByPlaceholderText("Search")).toBeNull();
    expect(published).not.toHaveBeenCalled();
  } finally {
    vi.useRealTimers();
    view.unmount();
    root.remove();
  }
});

it("retains the Search draft only for the same engagement input identity", () => {
  for (const entry of windowActionsSearchPanes.draftIdentity) {
    const window = (id: string | null, sessionActive?: boolean) => <Window id="draft-window" active search={{ sessionActive, input: { id: id ?? undefined, placeholder: uiDataLabel("Search") } }}>Body</Window>;
    const view = render(window(entry.before, entry.wasRunning));
    try {
      fireEvent.click(view.container.querySelector('[id="framework.window.draftWindow.search.toggle"]')!);
      fireEvent.change(view.getByPlaceholderText("Search"), { target: { value: "draft" } });
      expect((view.getByPlaceholderText("Search") as HTMLInputElement).value).toBe("draft");
      view.rerender(window(entry.after, entry.running));
      expect((view.getByPlaceholderText("Search") as HTMLInputElement).value, `${entry.before}:${entry.after}`).toBe(entry.keepsDraft ? "draft" : "");
    } finally { view.unmount(); }
  }
});

it("attaches actual Window pane chrome to its host edges in either direction and fold state", () => {
  for (const direction of paneEdges.directions) for (const folded of paneEdges.folds) {
    const view = render(<div dir={direction}><Window id="edge-window" fill utilityBar={<div>Tools</div>} utilityBarFolded={folded} actionPane={<div>Actions</div>} actionsFolded={folded} measures={<div>Options</div>} measuresFolded={folded} search={{ input: { placeholder: uiDataLabel("Search") } }}>
      {paneEdges.anchors.map(row => <Pane key={row.anchor} id={`edge-${row.anchor}`} anchor={row.anchor as Anchor} icon="app-window" label={uiDataLabel("Pane")} folded={folded}><div>Pane content</div></Pane>)}
    </Window></div>);
    try {
      for (const row of [...paneEdges.windowPanes, ...paneEdges.anchors.map(row => ({ ...row, slot: undefined }))]) {
        const pane = view.container.querySelector<HTMLElement>(row.slot ? `[data-slot="${row.slot}"]` : `[id="edge-${"anchor" in row ? row.anchor : ""}"]`)!;
        for (const edge of row.edges) expect(new Decimal(Number.parseFloat(pane.style[edge as "left"])).toNumber(), `${direction}:${folded}:${row.slot}:${edge}`).toBe(paneEdges.insetPx);
        expect(pane.style.maxHeight, `${direction}:${folded}:${row.slot}:maxHeight`).toBe("maxHeight" in row ? row.maxHeight : "calc(100% - (0px * 2))");
        expect(pane.style.maxWidth).not.toContain("spacing-single");
        const chrome = pane.querySelector('[data-window-frame]');
        expect(chrome).not.toBeNull();
        expect(pane.querySelector('[data-slot="window-pane-chrome-toggle"]')).not.toBeNull();
      }
      if (!folded) expect(view.container.querySelector('[data-slot="utility-bar-body"]')).not.toBeNull();
    } finally { view.unmount(); }
  }
});

it("keeps Actions and Search pane folds independent in both explicit locales", () => {
  for (const locale of searchRouting.locales) for (const entry of paneFolds.cases) {
    const root = document.createElement("div"), app = document.createElement("div"), portal = document.createElement("div");
    root.append(app, portal);
    document.body.append(root);
    const scope = createShellScope({ shellId: "pane-fold-" + locale.locale + "-" + entry.id, storage: createMemoryStoragePort(), initialLocale: locale.locale as "en" | "de" });
    scope.rootRef.current = root;
    scope.portalLayerRef.current = portal;
    const view = render(<ShellScopeProvider scope={scope}><Window id="fold-window" active actionPane={<div data-testid="fold-actions">Actions</div>} search={{ input: { placeholder: uiDataLabel(locale.placeholder) } }}>Body</Window></ShellScopeProvider>, { container: app });
    try {
      for (const kind of entry.clicks) fireEvent.click(app.querySelector('[id="framework.window.foldWindow.' + kind + '.toggle"]')!);
      expect(view.queryByTestId("fold-actions") !== null, locale.locale + ":" + entry.id).toBe(entry.actions);
      expect(view.queryByPlaceholderText(locale.placeholder) !== null, locale.locale + ":" + entry.id).toBe(entry.search);
    } finally {
      view.unmount();
      root.remove();
    }
  }
});

it("shows one pane body at a time in a mobile window, in both explicit locales", () => {
  for (const locale of searchRouting.locales) for (const entry of paneExclusive.cases) {
    const root = document.createElement("div"), app = document.createElement("div"), portal = document.createElement("div");
    root.append(app, portal);
    document.body.append(root);
    const scope = createShellScope({ shellId: "pane-exclusive-" + locale.locale + "-" + entry.id, storage: createMemoryStoragePort(), initialLocale: locale.locale as "en" | "de" });
    scope.rootRef.current = root;
    scope.portalLayerRef.current = portal;
    const view = render(<ShellScopeProvider scope={scope}><UiMobileProvider mobile><Window id="exclusive-window" active actionPane={<div data-testid="fold-actions">Actions</div>} search={{ input: { placeholder: uiDataLabel(locale.placeholder) } }}>Body</Window></UiMobileProvider></ShellScopeProvider>, { container: app });
    try {
      for (const kind of entry.clicks) fireEvent.click(app.querySelector('[id="framework.window.exclusiveWindow.' + kind + '.toggle"]')!);
      expect(view.queryByTestId("fold-actions") !== null, locale.locale + ":" + entry.id).toBe(entry.actions);
      expect(view.queryByPlaceholderText(locale.placeholder) !== null, locale.locale + ":" + entry.id).toBe(entry.search);
    } finally {
      view.unmount();
      root.remove();
    }
  }
});

it("unfolds only Search for admitted printable keys in either explicit locale", async () => {
  for (const locale of searchRouting.locales) for (const entry of searchRouting.cases) {
    const root = document.createElement("div"), app = document.createElement("div"), portal = document.createElement("div");
    root.append(app, portal);
    document.body.append(root);
    const scope = createShellScope({ shellId: "search-routing-" + locale.locale + "-" + entry.id, storage: createMemoryStoragePort(), initialLocale: locale.locale as "en" | "de" });
    scope.rootRef.current = root;
    scope.portalLayerRef.current = portal;
    const view = render(
      <ShellScopeProvider scope={scope}>
        <Window id="routing-window" active actionPane={<div data-testid="action-content">Actions</div>} search={{ input: { placeholder: uiDataLabel(locale.placeholder) } }}>Body</Window>
      </ShellScopeProvider>,
      { container: app },
    );
    try {
      expect(view.queryByPlaceholderText(locale.placeholder)).toBeNull();
      expect(view.queryByTestId("action-content")).toBeNull();
      fireEvent.keyDown(app, entry);
      await act(() => new Promise((resolve) => setTimeout(resolve, 5)));
      expect(view.queryByPlaceholderText(locale.placeholder) !== null, locale.locale + ":" + entry.id).toBe(entry.searchVisible);
      expect(view.queryByTestId("action-content") !== null, locale.locale + ":" + entry.id).toBe(entry.actionsVisible);
    } finally {
      view.unmount();
      root.remove();
    }
  }
});

// #region 🪜️ChromeStacking
/** 🪜️ The chrome-stacking law, replayed from `🧪️tests/🧫️fixtures/🪜️chrome-stacking.json`. jsdom computes no stacking, so this
 * suite asserts the STRUCTURE that makes the law hold (isolated body root, chrome panes as its siblings at the pane
 * level); the live `s` matrix probe replays the same fixture's intent against Chromium's hit-testing. */
type ChromeStackingFixture = {
  readonly bodyContentRoot: { readonly slot: string; readonly class: string };
  readonly chromeSlots: readonly string[];
  readonly chromeLevelClass: string;
  readonly cases: readonly { readonly name: string; readonly bodyLayerClass: string }[];
};
const fixture = chromeStacking as ChromeStackingFixture;

describe("Window chrome stacking", () => {
  for (const testCase of fixture.cases) {
    it(`keeps every chrome pane outside the isolated body root: ${testCase.name}`, () => {
      const { container } = render(
        <Window id="stacking-window" active fill actionPane={<div>Rows</div>} utilityBar={<div>Tools</div>} measures={<div>LOD</div>} search={{ input: { placeholder: uiDataLabel("Action") } }}>
          <div data-testid="body-layer" className={testCase.bodyLayerClass} />
        </Window>,
      );
      const body = container.querySelector('[data-slot="window-body"]');
      const root = body?.querySelector(`:scope > [data-slot="${fixture.bodyContentRoot.slot}"]`);
      expect(root).not.toBeNull();
      expect(root!.className.split(/\s+/u)).toContain(fixture.bodyContentRoot.class);
      expect(root!.contains(container.querySelector('[data-testid="body-layer"]'))).toBe(true);
      for (const slot of fixture.chromeSlots) {
        const pane = body!.querySelector(`[data-slot="${slot}"]`);
        expect(pane, slot).not.toBeNull();
        expect(root!.contains(pane), `${slot} must not live inside the isolated body root`).toBe(false);
        expect(pane!.parentElement, `${slot} is a sibling of the body root`).toBe(body);
        expect(pane!.className.split(/\s+/u), `${slot} paints at the chrome level`).toContain(fixture.chromeLevelClass);
      }
    });
  }
});

describe("Window chrome focus indicator", () => {
  const uiCss = readFileSync(join(import.meta.dirname, "../../../../🎨️styling/🖌️ui/🎨️.css"), "utf8");
  it("recolours the chip's lines instead of ringing a focused control, without erasing contained control borders", () => {
    expect(uiCss).not.toMatch(/\[data-window-frame-chip\] > \*\s*\{/u);
    expect(uiCss).toMatch(/\[data-window-frame-chip\]\s*\{[^}]*border-width: 0/u);
    expect(uiCss).not.toMatch(/\[data-window-frame-chip\][^{]*:focus-visible[^{]*\{[^}]*inset 0 0 0 var\(--stroke-default\) var\(--active-base\)/u);
    expect(uiCss).toMatch(/\[data-window-frame-chip\] :is\([^)]*\):focus-visible\s*\{\s*outline: none;\s*box-shadow: none;/u);
  });
  it("recolours the same hairline where the window already paints the accent", () => {
    expect(uiCss).toMatch(/\[data-shared-border-state="focus"\]\[data-focus-on-accent\]\s*\{\s*stroke: var\(--border-emphasized-color\);/u);
    expect(uiCss).not.toMatch(/\[data-focus-on-accent\]\s*\{[^}]*stroke-width:/u);
    expect(uiCss).toMatch(/:not\(\[role="tabpanel"\], \[data-window-frame\], \[data-slot="window"\]\) > :is\([^)]*\):focus-visible\s*\{\s*text-decoration: underline;/u);
  });
});
// #endregion 🪜️ChromeStacking

describe("Dock accessible names", () => {
  for (const locale of dockNames.locales) for (const stacked of [false, true]) {
    it(`announces authored titles and localized dock actions in ${locale.id}, stacked=${stacked}`, () => {
      const i18n = createShellI18nInstance(locale.id as "en" | "de");
      const view = render(
        <UiI18nProvider instance={i18n}>
          <Mode
            windows={dockNames.windows.map(window => ({ id: window.id, title: uiDataLabel(window.title), iconId: "app-window", children: <div>{window.title} body</div> }))}
            layout={stacked ? { kind: "stack", children: dockNames.windows.map(window => ({ kind: "window", windowKindId: window.id })), activeWindowId: dockNames.stackedActiveId } : { kind: "split", axis: "horizontal", children: dockNames.windows.map(window => ({ kind: "stack", children: [{ kind: "window", windowKindId: window.id }], activeWindowId: window.id })) }}
            activeWindowId={dockNames.windows[0].id}
            onActiveWindowChange={() => {}}
          />
        </UiI18nProvider>,
      );
      try {
        for (const window of dockNames.windows) {
          const tab = view.container.querySelector(`[data-slot="mode-dock-tab"][data-window-id="${window.id}"]`)!;
          const selector = within(tab as HTMLElement).getByRole(dockNames.semantics.tabRole, { name: window.title });
          const active = dockNames.windows.find(candidate => candidate.id === dockNames.stackedActiveId)!;
          const panel = view.getByRole(dockNames.semantics.panelRole, { name: stacked ? active.title : window.title });
          expect(selector.getAttribute("aria-selected")).toBe(String(stacked ? window.id === active.id : dockNames.semantics.selected));
          expect(selector.getAttribute("aria-controls")).toBe(panel.id);
          if (!stacked) expect(within(tab as HTMLElement).getByRole("button", { name: `${locale.focus}: ${window.title}` })).toBeTruthy();
          expect(within(tab as HTMLElement).getByRole("button", { name: `${locale.close}: ${window.title}` })).toBeTruthy();
          expect(tab.querySelector('[data-slot="drag-handle"]')?.getAttribute("aria-label")).toBe(locale.drag.replace("{{target}}", window.title));
        }
        if (!stacked) {
          fireEvent.click(view.container.querySelector('[data-slot="mode-dock-tab-focus"]')!);
          expect(view.getByRole("button", { name: `${locale.unfocus}: ${dockNames.windows[0]!.title}` })).toBeTruthy();
        }
      } finally {
        view.unmount();
        disposeShellI18nInstance(i18n);
      }
    });
  }
});

import contentClearance from "../🧫️fixtures/🚧️content-clearance/🔣️.json";
import { ChromeAwareWindowScrollSurface, Scrollable } from "@semio-tech/ui-react/source";

it("keeps the first chrome-aware content control reachable without changing scroll position", () => {
  for (const row of contentClearance.cases) {
    const bounds = vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockImplementation(function (this: HTMLElement) {
      const slot = this.getAttribute("data-slot");
      const top = slot === "window-dead-line-scroll" ? row.surfaceTop : slot === "scroll-area" ? row.chromeBottom : row.bodyTop;
      const bottom = slot === "window-engagement-overlay" ? Number(this.getAttribute("data-test-bottom") ?? row.chromeBottom) : top + 400;
      return { x: 0, y: top, top, bottom, left: 0, right: 600, width: 600, height: bottom - top, toJSON: () => ({}) };
    });
    const view = render(<div data-slot="window-body">
      {row.overlay ? <div data-slot="window-engagement-overlay">Actions</div> : null}
      <ChromeAwareWindowScrollSurface ref={(el) => { if (el) el.scrollTop = row.scrollTop; }}>
        <div data-window-content-layout={row.edgeless ? "edgeless" : "chrome-aware"}><button>Add row</button>{"nestedEdgeless" in row && row.nestedEdgeless ? <div data-window-content-layout="edgeless">Canvas</div> : null}{"nestedChromeBottom" in row ? <div data-slot="window-body"><div data-slot="window-engagement-overlay" data-test-bottom={row.nestedChromeBottom}>Nested actions</div></div> : null}</div>
        {"nestedScroller" in row && row.nestedScroller ? <Scrollable><div style={{ height: 1200 }}>Long details</div></Scrollable> : null}
      </ChromeAwareWindowScrollSurface>
    </div>);
    try {
      const surface = view.container.querySelector<HTMLElement>('[data-slot="window-dead-line-scroll"]')!;
      expect(Number.parseFloat(surface.style.paddingBlockStart) || 0, row.id).toBe(row.inset);
      expect(surface.scrollTop, row.id).toBe(row.scrollTop);
      const nestedScroller = surface.querySelector<HTMLElement>('[data-slot="scroll-area"]');
      if (nestedScroller) { expect(nestedScroller.scrollTop, row.id).toBe(0); expect(Number.parseFloat(nestedScroller.style.paddingBlockStart) || 0, row.id).toBe(0); }
      expect(within(surface).getByRole("button", { name: "Add row" })).toBeTruthy();
    } finally { view.unmount(); bounds.mockRestore(); }
  }
});

type ClearanceNode = { readonly tag: string; readonly layout?: string; readonly className?: string; readonly text?: string; readonly children?: readonly ClearanceNode[] };
const clearanceNode = (node: ClearanceNode, key: number): React.ReactElement =>
  React.createElement(node.tag, { key, className: node.className, "data-window-content-layout": node.layout }, node.text ?? node.children?.map(clearanceNode));

it("pads a window body below and above its floating chrome unless it is one lone scene", () => {
  const { frame, surface, overlays, cases } = contentClearance.bodies;
  for (const row of cases) {
    const bounds = vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockImplementation(function (this: HTMLElement) {
      const slot = this.getAttribute("data-slot");
      const { top, bottom } = overlays.find((overlay) => overlay.slot === slot) ?? (slot === "window-dead-line-scroll" ? surface : frame);
      return { x: 0, y: top, top, bottom, left: 0, right: 600, width: 600, height: bottom - top, toJSON: () => ({}) };
    });
    const view = render(<div data-slot="window-body">
      {overlays.map((overlay) => <div key={overlay.slot} data-slot={overlay.slot} />)}
      <ChromeAwareWindowScrollSurface data-window-content-layout={row.declared}>{(row.body as readonly ClearanceNode[]).map(clearanceNode)}</ChromeAwareWindowScrollSurface>
    </div>);
    try {
      const host = view.container.querySelector<HTMLElement>('[data-slot="window-dead-line-scroll"]')!;
      expect(Number.parseFloat(host.style.paddingBlockStart) || 0, row.id).toBe(row.start);
      expect(Number.parseFloat(host.style.paddingBlockEnd) || 0, row.id).toBe(row.end);
    } finally { view.unmount(); bounds.mockRestore(); }
  }
});

it("anchors window controls on the window edge as one gapless cells group", () => {
  const view = render(<Window id="controls-window" fill onClose={() => {}} onOpenInNewWindow={() => {}} controls={<button type="button">Extra</button>}><div>Body</div></Window>);
  try {
    const group = view.container.querySelector<HTMLElement>('[data-slot="window-controls"]')!;
    expect(group.hasAttribute("data-shared-border-group")).toBe(true);
    expect(group.hasAttribute("data-shared-border-cells")).toBe(true);
    expect(group.className).not.toMatch(/\bgap-/);
    const overlay = group.parentElement!;
    expect(overlay.className).toContain("top-0");
    expect(overlay.className).toContain("right-0");
    expect(overlay.className).not.toMatch(/\b(gap-|top-1|right-1)/);
    expect(group.querySelector(':scope > [data-shared-border-frame]')).not.toBeNull();
  } finally { view.unmount(); }
});

it("keeps the expanded Actions content plane spanning the whole frame, with the chip overlaid on it and no clip", () => {
  const view = render(<WindowChrome chipOnly titleChips={<button>Actions</button>} />);
  try {
    const stack = view.container.querySelector("[data-window-frame]");
    for (const open of [true, false, true]) {
      view.rerender(<WindowChrome chipOnly={!open} titleChips={<button>Actions</button>} body={<button>Import PNG</button>} />);
      expect(view.container.querySelector("[data-window-frame]")).toBe(stack);
      if (!open) {
        expect(view.queryByRole("button", { name: "Import PNG" })).toBeNull();
        continue;
      }
      const plane = view.getByRole("button", { name: "Import PNG" }).closest<HTMLElement>("[data-window-frame-content]")!;
      expect(plane.parentElement).toBe(stack);
      expect(plane.style.clipPath).toBe("");
      expect(plane.style.getPropertyValue("-webkit-clip-path")).toBe("");
      expect(view.getByRole("button", { name: "Actions" }).closest("[data-window-frame-chip]")?.closest("[data-window-frame]")).toBe(stack);
    }
  } finally {
    view.unmount();
  }
});

describe("Window Actions and Window Options panes", () => {
  const mounted = (width: number, withSearch = false, mobile = false, hidden = false) => {
    const root = document.createElement("div"), app = document.createElement("div"), portal = document.createElement("div");
    root.append(app, portal);
    document.body.append(root);
    const scope = createShellScope({ shellId: "pane-fit-" + width, storage: createMemoryStoragePort(), initialLocale: "en" });
    scope.rootRef.current = root;
    scope.portalLayerRef.current = portal;
    const rect = vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockImplementation(function (this: HTMLElement) {
      const measured = this.getAttribute("data-slot") === "window-body" ? width : 0;
      return { x: 0, y: 0, top: 0, bottom: 400, left: 0, right: measured, width: measured, height: 400, toJSON: () => ({}) };
    });
    const frame = (visible: boolean) => <ShellScopeProvider scope={scope}><UiMobileProvider mobile={mobile}><Window isVisible={visible} id="fit-window" active fill search={withSearch ? { input: { placeholder: uiDataLabel("Find") } } : undefined} actionPane={<div data-testid="actions-body">Actions</div>} measures={<div data-testid="options-body">Options</div>}>Body</Window></UiMobileProvider></ShellScopeProvider>;
    const view = render(frame(!hidden), { container: app });
    if (hidden) view.rerender(frame(true));
    return { app, view, done: () => { view.unmount(); rect.mockRestore(); root.remove(); } };
  };
  const toggle = (app: HTMLElement, id: string) => fireEvent.click(app.querySelector(`[id="framework.window.fitWindow.${id}"]`)!);

  it.each(mobileSearchClearance)("reserves the mobile Search row at $width px", ({ width, mobile, search, reserved }) => {
    const { app, done } = mounted(width, search, mobile);
    try {
      expect(app.querySelector<HTMLElement>('[data-slot="window-mobile-content"]')?.style.marginBlockStart ?? "").toBe(reserved ? "calc(var(--chip-row-height) + var(--window-frame-top-clearance, 0px))" : "");
    } finally { done(); }
  });

  it.each(paneGeometry.layouts.filter(layout => !layout.mobile && layout.width < 480))("measures a hidden $width px window when revealed", ({ width }) => {
    const { app, done } = mounted(width, true, false, true);
    try {
      const options = app.querySelector<HTMLButtonElement>('[id="framework.window.fitWindow.measures.unfold"]')!;
      expect(options.querySelector('[data-slot="inline-label"]')).toBeNull();
    } finally { done(); }
  });

  it.each(paneGeometry.layouts)("keeps Search and Window Options reachable at $width px", ({ width, mobile }) => {
    const { app, done } = mounted(width, true, mobile);
    try {
      const options = app.querySelector<HTMLButtonElement>('[id="framework.window.fitWindow.measures.unfold"]')!;
      expect(options.title || options.getAttribute("aria-label") || options.textContent).toBeTruthy();
      if (mobile || width < 480) expect(options.querySelector('[data-slot="inline-label"]')).toBeNull();
      fireEvent.click(options);
      toggle(app, "search.toggle");
      expect(app.querySelector('[data-slot="window-search-body"]')).not.toBeNull();
      expect(Boolean(app.querySelector('[data-slot="window-measures-body"]'))).toBe(width >= 900);
    } finally { done(); }
  });

  it("takes turns when both panes together are wider than the window", () => {
    const { app, view, done } = mounted(640);
    try {
      toggle(app, "engagement.toggle");
      toggle(app, "measures.unfold");
      expect(view.queryByTestId("options-body")).not.toBeNull();
      expect(view.queryByTestId("actions-body")).toBeNull();
    } finally { done(); }
  });

  it("keeps both panes open when they fit side by side", () => {
    const { app, view, done } = mounted(1200);
    try {
      toggle(app, "engagement.toggle");
      toggle(app, "measures.unfold");
      expect(view.queryByTestId("options-body")).not.toBeNull();
      expect(view.queryByTestId("actions-body")).not.toBeNull();
    } finally { done(); }
  });

  it("closes the pane opened last on Escape and consumes the key", () => {
    const { app, view, done } = mounted(1200);
    try {
      toggle(app, "engagement.toggle");
      toggle(app, "measures.unfold");
      expect(fireEvent.keyDown(app, { key: "Escape" })).toBe(false);
      expect(view.queryByTestId("options-body")).toBeNull();
      expect(view.queryByTestId("actions-body")).not.toBeNull();
      expect(fireEvent.keyDown(app, { key: "Escape" })).toBe(false);
      expect(view.queryByTestId("actions-body")).toBeNull();
      expect(fireEvent.keyDown(app, { key: "Escape" })).toBe(true);
    } finally { done(); }
  });

  it("closes the pane on Escape while a control inside it has focus, even when a global binding prevents the key", () => {
    const { app, view, done } = mounted(1200);
    const binding = (event: KeyboardEvent) => event.preventDefault();
    document.addEventListener("keydown", binding);
    try {
      toggle(app, "engagement.toggle");
      const control = document.createElement("button");
      control.dataset.slot = "tree-label";
      view.getByTestId("actions-body").appendChild(control);
      control.focus();
      fireEvent.keyDown(control, { key: "Escape" });
      expect(view.queryByTestId("actions-body")).toBeNull();
    } finally { document.removeEventListener("keydown", binding); done(); }
  });

  it("leaves Escape to an open popover and to an inline edit inside the pane", () => {
    const { app, view, done } = mounted(1200);
    try {
      toggle(app, "engagement.toggle");
      const input = document.createElement("input");
      view.getByTestId("actions-body").appendChild(input);
      fireEvent.keyDown(input, { key: "Escape" });
      expect(view.queryByTestId("actions-body")).not.toBeNull();
      const popover = document.createElement("div");
      popover.setAttribute("data-popover-boundary", "x");
      document.body.appendChild(popover);
      fireEvent.keyDown(app, { key: "Escape" });
      expect(view.queryByTestId("actions-body")).not.toBeNull();
      popover.remove();
      fireEvent.keyDown(app, { key: "Escape" });
      expect(view.queryByTestId("actions-body")).toBeNull();
    } finally { done(); }
  });
});

it("shows the armed tool's next step while the Actions pane is folded and announces only its changes", () => {
  for (const entry of toolSteps.cases) {
    const window = (step: string | null) => <Window id="step-window" engagement={step ? { sessionActive: true, status: [{ id: "engagement-step", content: step }, { id: "other", content: "Storey 1" }] } : undefined}>Body</Window>;
    const view = render(window(null));
    try {
      const announcement = view.container.querySelector('[data-slot="window-tool-announcement"]')!;
      expect(announcement.getAttribute("aria-live"), entry.locale).toBe("polite");
      expect(announcement.textContent).toBe("");
      view.rerender(window(entry.first));
      expect(announcement.textContent).toBe(entry.first);
      expect(view.container.querySelector('[data-slot="window-tool-step-text"]')!.textContent).toBe(entry.first);
      view.rerender(window(entry.next));
      expect(view.container.querySelector('[data-slot="window-tool-announcement"]')).toBe(announcement);
      expect(announcement.textContent).toBe(entry.next);
      fireEvent.click(view.container.querySelector('[id="framework.window.stepWindow.engagement.toggle"]')!);
      expect(view.container.querySelector('[data-slot="window-tool-step"]')).toBeNull();
      expect(view.container.querySelector('[data-slot="engagement-step-heading"]')!.textContent).toBe(entry.next);
      view.rerender(window(null));
      expect(announcement.textContent).toBe("");
    } finally { view.unmount(); }
  }
});

it("keeps a prompt value button pointer-interactive in the transparent tool band", () => {
  const { label, step, slot, interactiveClass, transparentClass } = toolSteps.valueControl;
  const selectValue = vi.fn();
  const view = render(<WindowToolBand engagement={{
    sessionActive: true,
    status: [{ id: "engagement-step", content: step }],
    options: [{ id: "diameter", icon: { kind: "text", text: label }, onPress: selectValue }],
  }} />);
  try {
    const button = view.getByRole("button", { name: label });
    expect(button.getAttribute("data-slot")).toBe(slot);
    expect(button.classList.contains(interactiveClass)).toBe(true);
    expect(button.closest('[data-slot="window-tool-band"]')?.firstElementChild?.classList.contains(transparentClass)).toBe(true);
    button.focus();
    expect(document.activeElement).toBe(button);
    fireEvent.click(button);
    expect(selectValue).toHaveBeenCalledTimes(1);
  } finally { view.unmount(); }
});

it("unfolds the Utilities rail when a tool with options is armed and lets the person fold it again", () => {
  const window = (reveal: string | undefined) => <Window id="reveal-window" utilityBar={<div data-testid="tool-options">Options</div>} revealUtilityBar={reveal}>Body</Window>;
  const view = render(window(undefined));
  try {
    expect(view.queryByTestId("tool-options")).toBeNull();
    view.rerender(window("wall"));
    expect(view.queryByTestId("tool-options")).not.toBeNull();
    fireEvent.click(view.container.querySelector('[id="framework.window.revealWindow.utilityBar.fold"]')!);
    view.rerender(window("wall"));
    expect(view.queryByTestId("tool-options")).toBeNull();
    view.rerender(window("door"));
    expect(view.queryByTestId("tool-options")).not.toBeNull();
  } finally { view.unmount(); }
});

it("announces the result of a background check once, never its progress", () => {
  const window = (id: string, content: string) => <Window id="check-window" actionsFolded={false} engagement={{ status: [{ id: "storey", content: "Storey 1" }, { id, content }] }}>Body</Window>;
  const view = render(window("engagement-progress", "Checking model… 10%"));
  try {
    const announcement = view.container.querySelector('[data-slot="window-result-announcement"]')!;
    const live = view.container.querySelector('[data-slot="engagement-status"]')!;
    for (const progress of ["Checking model… 10%", "Checking model… 60%"]) {
      view.rerender(window("engagement-progress", progress));
      expect(announcement.textContent).toBe("");
      expect(live.textContent).toBe("Storey 1");
      expect(view.container.querySelector('[data-slot="engagement-check"]')!.textContent).toBe(progress);
    }
    view.rerender(window("engagement-result", "Errors: 2"));
    expect(announcement.textContent).toBe("Errors: 2");
    expect(live.textContent).toBe("Storey 1");
  } finally { view.unmount(); }
});

it("shows the check result on neutral ground, never as an active control", () => {
  const view = render(<Window id="result-window" engagement={{ sessionActive: false, status: [{ id: "engagement-result", content: "No problems" }] }}>Body</Window>);
  try {
    const shown = view.container.querySelector('[data-slot="window-tool-result"] span')!;
    expect(shown.textContent).toBe("No problems");
    expect(shown.className).toContain("bg-background");
    expect(shown.className).not.toContain("bg-active");
  } finally { view.unmount(); }
});

it("types a key into the entry field only when no shortcut took it, however late the shortcut registered", async () => {
  const scope = createShellScope({ storage: createMemoryStoragePort(), initialLocale: "en" });
  const taken: string[] = [], sent: string[] = [];
  const Shortcuts = () => {
    useShellKeydown(scope.rootRef, (event) => { if (event.key === "m") { taken.push(event.key); event.preventDefault(); } });
    return null;
  };
  const shell = (round: number) => <div ref={(node) => { scope.rootRef.current = node; }}><ShellScopeProvider scope={scope}><Window id="order-window" active search={{ input: { id: "order-window.entry", placeholder: uiDataLabel("Length"), value: "", onChange: (text) => sent.push(text) } }}><button type="button" data-testid="drawing">Drawing</button></Window><Shortcuts key={round} /></ShellScopeProvider></div>;
  const view = render(shell(0));
  try {
    for (const round of [1, 2, 3]) view.rerender(shell(round));
    const drawing = view.getByTestId("drawing");
    drawing.focus();
    fireEvent.keyDown(drawing, { key: "m" });
    await Promise.resolve();
    expect(taken).toEqual(["m"]);
    expect(document.activeElement).toBe(drawing);
    fireEvent.keyDown(drawing, { key: "5" });
    await vi.waitFor(() => expect((document.activeElement as HTMLInputElement).value).toBe("5"));
    expect(sent, "the program hears each key once").toEqual(["5"]);
  } finally { view.unmount(); }
});

it("renders only the window whose descriptor changed", () => {
  const renders: Record<string, number> = {};
  const windowOf = (id: string) => ({ id, title: uiDataLabel(id), iconId: "app-window" as const, children: <p>{id}</p>, get skeleton() { renders[id] = (renders[id] ?? 0) + 1; return null; } });
  const kept = { plan: windowOf("plan"), world: windowOf("world"), section: windowOf("section") };
  const layout = { kind: "split" as const, axis: "horizontal" as const, children: Object.keys(kept).map((id) => ({ kind: "stack" as const, children: [{ kind: "window" as const, windowKindId: id }] })) };
  const mode = (windows: Record<string, ReturnType<typeof windowOf>>) => <Mode windows={Object.values(windows)} activeWindowId="plan" onActiveWindowChange={() => {}} layout={layout} />;
  const view = render(mode(kept));
  try {
    const before = { ...renders };
    expect(Object.keys(before).sort()).toEqual(["plan", "section", "world"]);
    view.rerender(mode({ ...kept, plan: windowOf("plan") }));
    expect({ plan: renders.plan! > before.plan!, world: renders.world! - before.world!, section: renders.section! - before.section! }).toEqual({ plan: true, world: 0, section: 0 });
  } finally { view.unmount(); }
});

it("takes catalogue tools from Actions to the viewport and mounts their value field outside Search", () => {
  const submitted = vi.fn();
  const draft = vi.fn();
  const window = (running: boolean) => (
    <Window id="catalogue-window" active actionPane={<button type="button">Line</button>}
      search={running
        ? { surface: "interaction", sessionActive: true, input: { placeholder: uiDataLabel("Length"), onChange: draft, onSubmit: submitted } }
        : { input: { placeholder: uiDataLabel("Find command") } }}
      engagement={running ? { sessionActive: true, status: [{ id: "engagement-step", content: "Pick the endpoint" }] } : undefined}>
      <div data-engagement-viewport tabIndex={0} data-testid="drawing" />
    </Window>
  );
  const view = render(window(false));
  try {
    expect(view.container.querySelector('[data-slot="window-interaction-line"]')).toBeNull();
    fireEvent.click(view.container.querySelector('[data-slot="window-engagement-overlay"] [data-slot="window-pane-chrome-toggle"]')!);
    view.getByRole("button", { name: "Line" }).focus();
    view.rerender(window(true));
    expect(view.queryByRole("button", { name: "Line" })).toBeNull();
    expect(view.container.querySelector('[data-slot="window-search-overlay"]')).toBeNull();
    expect(document.activeElement).toBe(view.getByTestId("drawing"));
    const field = view.getByRole("textbox", { name: "Length" });
    expect(field.closest('[data-slot="window-interaction-line"]')).not.toBeNull();
    expect(document.getElementById(field.getAttribute("aria-describedby") ?? "")?.textContent).toBe("Pick the endpoint");
    fireEvent.change(field, { target: { value: "2.75" } });
    field.focus();
    fireEvent.keyDown(field, { key: "Enter" });
    expect(draft).toHaveBeenCalledWith("2.75");
    expect(submitted).toHaveBeenCalledWith("2.75");
    view.rerender(window(false));
    expect(view.container.querySelector('[data-slot="window-search-overlay"]')).not.toBeNull();
    expect(view.container.querySelector('[data-slot="window-interaction-line"]')).toBeNull();
  } finally { view.unmount(); }
});

it.each(errorCases)("keeps the window failure readable in a $width pixel pane", ({ locale, message }) => {
  const scope = createShellScope({ storage: createMemoryStoragePort(), initialLocale: locale as "en" | "de" });
  const view = render(<ShellScopeProvider scope={scope}><Window fill id="failed" error={new Error(message)}>Editor</Window></ShellScopeProvider>);
  try {
    const alert = view.getByRole("alert");
    expect(alert.textContent).toContain(message);
    const group = alert.closest('[role="group"]')!;
    expect(group.getAttribute("tabindex")).toBe("0");
    expect(group.classList.contains("overflow-auto")).toBe(true);
    expect(group.querySelectorAll("[data-shared-border-frame]")).toHaveLength(1);
    expect(view.queryByText("Editor")).toBeNull();
  } finally {
    view.unmount();
    disposeShellI18nInstance(scope.i18n);
  }
});
