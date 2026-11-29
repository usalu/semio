// #region 🔌️Adapters
import { act, render } from "@testing-library/react";
import * as React from "react";
import { describe, expect, it } from "vitest";
import { liveTreePanelDefinition, PanelTreeUnitsPane } from "@semio-tech/ui-react";
import { createMemoryStoragePort } from "../../../../🔨️modules/🗄️storage-port/🟦️.ts";
import { useShellChromePanelBoxes } from "../../../../🔨️modules/🛟️chrome-safe-area/🟦️.tsx";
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
const tabs = [singleTreeLeaf({ id: "occupancy.tab", icon: "layers", name: "Tab", order: 0, tree: { sections: [{ id: "occupancy.root", label: "Root", items: [] }] } })];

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
