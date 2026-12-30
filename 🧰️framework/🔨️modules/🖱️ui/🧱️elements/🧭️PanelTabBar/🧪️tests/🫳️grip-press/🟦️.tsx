/** 🫳️ A press on a panel tab opens its panel wherever it lands, the drag grip included; only a drag keeps it shut. Touch layouts widen the grip to most of an icon tab. `user-event` is the independent mouse, finger and keyboard. */
// @vitest-environment jsdom
import { act, cleanup, render, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import * as React from "react";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { Panel, PanelChromeTabBar, type PanelTabNode } from "@semio-tech/ui-react";
import { PanelDockContext, type PanelDockContextValue } from "../../../../🔨️modules/🧲️panel-dock/🟦️.tsx";
import law from "./🔣️.json" with { type: "json" };

const { anchor, tabId, tabName, rows } = law.panel;
const tabs: readonly PanelTabNode[] = [{ kind: "leaf", id: tabId, icon: () => null, name: tabName, trees: [{ id: "tree", tree: { sections: [{ id: "section", items: rows.map((id) => ({ id, label: id, control: <button type="button">{id}</button> })) }] } }] }];

let drag: (dragging: string | null) => void = () => undefined;

function Harness() {
  const [visible, onVisibleChange] = React.useState(false);
  const [activeTabPath, onActiveTabPathChange] = React.useState<readonly string[]>([tabId]);
  const [dragTabId, setDragTabId] = React.useState<string | null>(null);
  drag = setDragTabId;
  const dock: PanelDockContextValue = { dragTabId, draggedSubtreeIds: null, dropTarget: null, startTabDrag: () => undefined, registerTabRowDropTarget: () => undefined, onTreeUnitDockDrop: () => undefined };
  const selection = { tabs, visible, onVisibleChange, activeTabPath, onActiveTabPathChange };
  return (
    <PanelDockContext.Provider value={dock}>
      <PanelChromeTabBar anchor={anchor as "top-right"} {...selection} />
      <Panel anchor={anchor as "top-right"} tabBarHost="chrome" {...selection} />
    </PanelDockContext.Provider>
  );
}

const tab = () => document.querySelector<HTMLButtonElement>(`[data-tab-id="${tabId}"]`)!;
const targets = { tab, grip: () => tab().querySelector<HTMLElement>('[data-slot="drag-handle"]')!, label: () => tab().querySelector<HTMLElement>('[data-slot="inline-label"]')! };
const panel = () => document.querySelector<HTMLElement>('[data-slot="panel"]');
const frames = () => new Promise((resolve) => setTimeout(resolve, 100));

beforeEach(() => {
  Object.defineProperty(window, "innerWidth", { configurable: true, value: 960 });
  Element.prototype.scrollIntoView = () => {};
});
afterEach(() => cleanup());

describe("a press on a panel tab", () => {
  for (const press of law.presses) {
    it(`${press.id} ${press.opens ? "opens" : "does not open"} the panel`, async () => {
      const user = userEvent.setup();
      render(<Harness />);
      const target = targets[press.on as keyof typeof targets]();
      if (press.input === "mouse" && press.dragged) {
        await user.pointer({ keys: "[MouseLeft>]", target });
        act(() => drag(tabId));
        act(() => drag(null));
        await user.pointer({ keys: "[/MouseLeft]", target });
      } else if (press.input === "mouse") await user.pointer({ keys: "[MouseLeft]", target });
      else if (press.input === "touch") await user.pointer({ keys: "[TouchA]", target });
      else {
        tab().focus();
        await user.keyboard(press.input === "Enter" ? "{Enter}" : " ");
      }
      await frames();
      expect(panel() !== null).toBe(press.opens);
    });
  }

  it("opened from the keyboard takes the focus, and Escape closes it and gives the focus back", async () => {
    const user = userEvent.setup();
    render(<Harness />);
    tab().focus();
    await user.keyboard("{Enter}");
    await waitFor(() => expect(panel()?.contains(document.activeElement)).toBe(true));
    await user.keyboard("{Escape}");
    await waitFor(() => expect(panel()).toBeNull());
    await waitFor(() => expect(document.activeElement).toBe(tab()));
  });
});
