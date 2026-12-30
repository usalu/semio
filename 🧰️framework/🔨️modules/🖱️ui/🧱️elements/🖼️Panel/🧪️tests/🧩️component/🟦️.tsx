// #region 🔌️Adapters
import { act, fireEvent, render } from "@testing-library/react";
import * as React from "react";
import { describe, expect, it } from "vitest";
import { liveTreePanelDefinition, PanelChromeTabBar, PanelTreeUnitsPane } from "@semio-tech/ui-react";
import { TREE_SEARCH_MIN_ROWS } from "../../../🌳️Tree/🔎️search/🟦️.ts";
import focusCases from "./open.json";
import { createMemoryStoragePort } from "../../../../🔨️modules/🗄️storage-port/🟦️.ts";
import { publishShellNavbarLeadingEndPx, useShellChromePanelBoxes } from "../../../../🔨️modules/🛟️chrome-safe-area/🟦️.tsx";
import { Panel } from "../../🟦️.tsx";
import { createShellScope, ShellScopeProvider } from "../../../🐚️ShellScope/🟦️.tsx";
import { singleTreeLeaf } from "../../../🧭️PanelTabBar/🟦️.tsx";
// #endregion 🔌️Adapters

// #region 📡️LiveTreeUnit
describe("📡️ live panel tree unit", () => {
  it("follows its source on every notification while the host that composed the tab never re-renders", () => {
    let rows = ["alpha"];
    const listeners = new Set<() => void>();
    let builds = 0;
    const source = liveTreePanelDefinition(
      (listener) => {
        listeners.add(listener);
        return () => void listeners.delete(listener);
      },
      () => rows,
      (current) => {
        builds += 1;
        return { sections: [{ id: "rows", label: "Rows", items: current.map((row) => ({ id: row, label: row })) }] };
      },
    );
    let hostRenders = 0;
    const Host = () => {
      hostRenders += 1;
      return <PanelTreeUnitsPane tabId="tab" units={[{ id: "tab.tree", tree: source }]} />;
    };
    const view = render(<Host />);
    expect(view.getByText("alpha")).toBeTruthy();
    act(() => {
      rows = ["alpha", "beta"];
      for (const listener of listeners) listener();
    });
    expect(view.getByText("beta")).toBeTruthy();
    act(() => {
      for (const listener of listeners) listener();
    });
    expect(hostRenders, "the host rendered once, at mount").toBe(1);
    expect(builds, "one config per value, however often the pane re-reads it").toBe(2);
  });
});
// #endregion 📡️LiveTreeUnit

// #region 📏️PanelOccupancy
const Layers = ({ size }: { size?: number }) => <svg width={size} height={size} aria-hidden />;
const tabs = [singleTreeLeaf({ id: "occupancy.tab", icon: Layers, name: "Tab", order: 0, tree: { sections: [{ id: "occupancy.root", label: "Root", items: [] }] } })];

describe("📏️ panel occupancy", () => {
  it("publishes the open panel box on mount and retracts it on close", () => {
    const original = Element.prototype.getBoundingClientRect;
    const root = document.createElement("div");
    document.body.append(root);
    const scope = createShellScope({ shellId: "panel-occupancy", storage: createMemoryStoragePort(), initialLocale: "en" });
    scope.rootRef.current = root;
    Element.prototype.getBoundingClientRect = function () {
      return this.getAttribute("data-slot") === "panel" ? ({ x: 0, y: 0, left: 0, top: 0, right: 300, bottom: 600, width: 300, height: 600, toJSON: () => ({}) } as DOMRect) : original.call(this);
    };
    let seen: ReturnType<typeof useShellChromePanelBoxes> = [];
    const Probe = () => {
      seen = useShellChromePanelBoxes(root);
      return null;
    };
    const view = (visible: boolean) => (
      <ShellScopeProvider scope={scope}>
        <Probe />
        <Panel anchor="top-left" visible={visible} size={300} tabs={tabs} />
      </ShellScopeProvider>
    );
    const mounted = render(view(true));
    try {
      expect(seen.map((entry) => ({ anchor: entry.anchor, box: entry.box }))).toEqual([{ anchor: "top-left", box: { left: 0, top: 0, right: 300, bottom: 600 } }]);
      act(() => mounted.rerender(view(false)));
      expect(seen).toEqual([]);
    } finally {
      mounted.unmount();
      root.remove();
      Element.prototype.getBoundingClientRect = original;
    }
  });
});
// #endregion 📏️PanelOccupancy

// #region 🫧️TransientStrip
describe("🫧️ strip-only chrome-hosted panel", () => {
  const strip = [{ kind: "leaf", id: "tool.brush", icon: Layers, name: "Brush", order: 0 }] as unknown as React.ComponentProps<typeof Panel>["tabs"];
  const mount = (onVisibleChange: (visible: boolean) => void, tabList: React.ComponentProps<typeof Panel>["tabs"] = strip, transient = true, holdsInput = false) =>
    render(
      <div>
        <button type="button" data-testid="outside">outside</button>
        <Panel anchor="bottom-middle" tabBarHost="chrome" transient={transient} holdsInput={holdsInput} visible tabs={tabList} activeTabPath={[tabList[0]!.id]} onVisibleChange={onVisibleChange} />
      </div>,
    );

  it("does not clip its upward-growing rows and folds on Escape and on an outside press, not on an inside press", () => {
    const calls: boolean[] = [];
    const view = mount((visible) => calls.push(visible));
    const stack = view.container.querySelector<HTMLElement>('[data-slot="window-chrome-stack"]')!;
    expect(stack.className).toMatch(/(?:^|\s)overflow-visible(?:\s|$)/);
    expect(stack.className).not.toContain("overflow-clip");
    fireEvent.pointerDown(stack);
    expect(calls).toEqual([]);
    fireEvent.keyDown(document.body, { key: "Escape" });
    expect(calls).toEqual([false]);
    fireEvent.pointerDown(view.getByTestId("outside"));
    expect(calls).toEqual([false, false]);
  });

  it("keeps a form in progress open on an outside press and still folds on Escape", () => {
    const calls: boolean[] = [];
    const view = mount((visible) => calls.push(visible), strip, true, true);
    fireEvent.pointerDown(view.getByTestId("outside"));
    expect(calls).toEqual([]);
    fireEvent.keyDown(document.body, { key: "Escape" });
    expect(calls).toEqual([false]);
  });

  it("stays pinned unless it is transient", () => {
    const calls: boolean[] = [];
    mount((visible) => calls.push(visible), strip, false);
    fireEvent.keyDown(document.body, { key: "Escape" });
    fireEvent.pointerDown(document.body);
    expect(calls).toEqual([]);
  });
});
// #endregion 🫧️TransientStrip

// #region 🦶️HostedBandRow
describe("🦶️ chrome-hosted panel band row", () => {
  const items = Array.from({ length: TREE_SEARCH_MIN_ROWS }, (_, index) => ({ id: String(index), label: String(index) }));
  const nested = [{ kind: "branch", id: "command", icon: Layers, name: "Command", order: 0, children: [singleTreeLeaf({ id: "document", icon: Layers, name: "Document", order: 0, tree: { sections: [{ id: "documents", label: "Documents", items }] } }), { kind: "leaf", id: "transfer", icon: Layers, name: "Transfer", order: 1, trees: [] }] }] as unknown as React.ComponentProps<typeof Panel>["tabs"];

  const focusActivations = (["chrome", "panel"] as const).flatMap(host => focusCases.map(({ detail, focus }) => ({ host, detail, focus })));
  it.each(focusActivations)("routes focus to $focus from the folded $host tab", ({ host, detail, focus }) => {
    const originalScroll = Element.prototype.scrollIntoView;
    Element.prototype.scrollIntoView = () => {};
    const root = document.createElement("div");
    document.body.append(root);
    const scope = createShellScope({ shellId: "panel-keyboard-open", storage: createMemoryStoragePort(), initialLocale: "en" });
    scope.rootRef.current = root;
    const Host = () => {
      const [visible, setVisible] = React.useState(false);
      const [path, setPath] = React.useState<readonly string[]>([]);
      const selection = { tabs: nested, visible, onVisibleChange: setVisible, activeTabPath: path, onActiveTabPathChange: setPath };
      return <ShellScopeProvider scope={scope}>{host === "chrome" && <PanelChromeTabBar anchor="bottom-middle" {...selection} />}<Panel anchor="bottom-middle" tabBarHost={host} {...selection} /></ShellScopeProvider>;
    };
    let view: { unmount(): void } | undefined;
    try {
      view = render(<Host />, { container: root });
      const folded = host === "chrome" ? '[data-slot="panel-chrome-tab-bar"]' : '[data-slot="panel"][data-panel-visible="false"]';
      const source = root.querySelector<HTMLButtonElement>(folded + ' button[data-tab-id="command"]')!;
      expect(source).toBeTruthy();
      source.focus();
      expect(document.activeElement).toBe(source);
      fireEvent.click(source, { detail });
      const content = root.querySelector<HTMLElement>('[data-slot="panel"][data-panel-visible="true"] [data-slot="panel-content"]')!;
      expect(content).toBeTruthy();
      expect(content.contains(document.activeElement)).toBe(focus === "search");
      if (focus === "search") {
        expect(document.activeElement).toBe(content.querySelector('[role="searchbox"]'));
        fireEvent.keyDown(document.activeElement!, { key: "Escape" });
        const restored = root.querySelector(folded + ' button[data-tab-id="command"]');
        expect(restored).toBeTruthy();
        expect(document.activeElement).toBe(restored);
      }
    } finally {
      view?.unmount();
      root.remove();
      Element.prototype.scrollIntoView = originalScroll;
    }
  });

  it("keeps nested navigation in the fixed cap and outside the scrolling content", () => {
    const view = render(<Panel anchor="bottom-middle" tabBarHost="chrome" visible tabs={nested} activeTabPath={["command", "transfer"]} />);
    const chip = view.container.querySelector<HTMLElement>("[data-window-frame-chip]")!;
    const body = view.container.querySelector<HTMLElement>('[data-slot="panel-content"]')!;
    const names = (root: HTMLElement) => ["Command", "Document", "Transfer"].filter((name) => root.textContent!.includes(name));
    expect(names(chip)).toEqual(["Command", "Document", "Transfer"]);
    expect(names(body)).toEqual([]);
    expect(chip.querySelectorAll('[data-slot="panel-tabs"]')).toHaveLength(2);
    expect(chip.querySelector('[role="tab"][aria-selected="true"]')?.textContent).toContain("Transfer");
    expect(chip.closest('[data-slot="scroll-area-viewport"]')).toBeNull();
  });
});
// #endregion 🦶️HostedBandRow

// #region 🍔️MenuBarStaysFree
describe("🍔️ menu bar stays free", () => {
  it("starts an open top-left panel where the navbar's leading controls end, and no other panel", () => {
    const root = document.createElement("div");
    document.body.append(root);
    const scope = createShellScope({ shellId: "panel-leading", storage: createMemoryStoragePort(), initialLocale: "en" });
    scope.rootRef.current = root;
    const mounted = render(<ShellScopeProvider scope={scope}><Panel anchor="top-left" tabBarHost="chrome" visible tabs={tabs} /><Panel anchor="bottom-left" tabBarHost="chrome" visible tabs={tabs} /></ShellScopeProvider>);
    try {
      const left = (anchor: string) => mounted.container.querySelector<HTMLElement>(`[data-slot="panel"][data-anchor="${anchor}"]`)!.style.left;
      expect(left("top-left")).not.toBe("229px");
      act(() => publishShellNavbarLeadingEndPx(root, 229));
      expect([left("top-left"), left("bottom-left") === "229px"]).toEqual(["229px", false]);
    } finally {
      mounted.unmount();
      root.remove();
    }
  });
});
// #endregion 🍔️MenuBarStaysFree
