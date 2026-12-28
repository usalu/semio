/** ⌨️ A panel tab pressed from the keyboard hands the focus to the panel and takes it back on Escape; `user-event` is the independent keyboard. */
// @vitest-environment jsdom
import { cleanup, render, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import * as React from "react";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { Panel, PanelChromeTabBar, type PanelTabNode } from "@semio-tech/ui-react";
import cases from "./🔣️.json";

const { anchor, tabId, tabName, rows } = cases.panel;
const tabs: readonly PanelTabNode[] = [{ kind: "leaf", id: tabId, icon: () => null, name: tabName, trees: [{ id: "tree", tree: { sections: [{ id: "section", items: rows.map((id) => ({ id, label: id, control: <button type="button" id={id}>{id}</button> })) }] } }] }];

function Harness() {
  const [visible, onVisibleChange] = React.useState(false);
  const [activeTabPath, onActiveTabPathChange] = React.useState<readonly string[]>([tabId]);
  const selection = { tabs, visible, onVisibleChange, activeTabPath, onActiveTabPathChange };
  return (
    <>
      <PanelChromeTabBar anchor={anchor as "top-right"} {...selection} />
      <Panel anchor={anchor as "top-right"} tabBarHost="chrome" {...selection} />
    </>
  );
}

const chromeButton = () => document.querySelector<HTMLButtonElement>(`[data-slot="panel-chrome-tab-bar"] [data-tab-id="${tabId}"]`)!;
const panel = () => document.querySelector<HTMLElement>('[data-slot="panel"]');
const body = () => panel()!.querySelector<HTMLElement>('[data-slot="panel-body-stack"]')!;
const frames = () => new Promise((resolve) => setTimeout(resolve, 100));

beforeEach(() => {
  Object.defineProperty(window, "innerWidth", { configurable: true, value: 1280 });
  Element.prototype.scrollIntoView = () => {};
});
afterEach(() => cleanup());

describe("panel keyboard opening", () => {
  for (const opening of cases.openings) {
    it(`${opening.id}: ${opening.focusMovesIntoPanel ? "moves" : "leaves"} the focus`, async () => {
      const user = userEvent.setup();
      render(<Harness />);
      if (opening.press === null) await user.click(chromeButton());
      else {
        chromeButton().focus();
        await user.keyboard(opening.press);
      }
      await waitFor(() => expect(panel()).not.toBeNull());
      await frames();
      if (!opening.focusMovesIntoPanel) {
        expect(body().contains(document.activeElement)).toBe(false);
        return;
      }
      const taken = document.activeElement;
      expect(body().contains(taken)).toBe(true);
      (taken as HTMLElement).blur();
      body().setAttribute("tabindex", "-1");
      body().focus();
      await user.tab();
      expect(document.activeElement).toBe(taken);
      await user.keyboard("{Escape}");
      await waitFor(() => expect(panel()).toBeNull());
      await waitFor(() => expect(document.activeElement).toBe(chromeButton()));
    });
  }

  it("returns the focus to the tab when the panel folds from its own tab", async () => {
    const user = userEvent.setup();
    render(<Harness />);
    chromeButton().focus();
    await user.keyboard("{Enter}");
    await waitFor(() => expect(body().contains(document.activeElement)).toBe(true));
    panel()!.querySelector<HTMLElement>(`[data-tab-id="${tabId}"]`)!.focus();
    await user.keyboard("{Enter}");
    await waitFor(() => expect(panel()).toBeNull());
    await waitFor(() => expect(document.activeElement).toBe(chromeButton()));
  });
});
