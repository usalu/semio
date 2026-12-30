/** ⎋️ A panel nested in a shell that wants Escape too: the window pane, the running tool, the step back to the drawing and the viewport's selection. Focus inside the panel gives the panel the key; the phone's sheet follows the same rule. */
// @vitest-environment jsdom
import { cleanup, render, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import * as React from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { Layout, Panel, PanelChromeTabBar, type PanelTabNode } from "@semio-tech/ui-react";
import { registerEscapeSurfaceV1 } from "../../../../🔨️modules/🪟️window-pane-exclusivity/🟦️.ts";
import law from "./🔣️.json" with { type: "json" };

const { anchor, tabId, tabName, rows } = law.panel;
const extra: Record<string, React.ReactElement> = {
  draft: <input aria-label="extra" data-draft-dirty="true" defaultValue="x" />,
  search: <input aria-label="extra" type="search" defaultValue="x" />,
  menu: <div role="menu"><button type="button" aria-label="extra">item</button></div>,
  text: <input aria-label="extra" defaultValue="x" />,
};
const tabsWith = (markup?: string): readonly PanelTabNode[] => [{ kind: "leaf", id: tabId, icon: () => null, name: tabName, trees: [{ id: "tree", tree: { sections: [{ id: "section", items: rows.map((id, index) => ({ id, label: id, control: index === 0 && markup ? extra[markup]! : <button type="button">{id}</button> })) }] } }] }];

function Desktop({ markup }: { readonly markup?: string }) {
  const [visible, onVisibleChange] = React.useState(false);
  const [activeTabPath, onActiveTabPathChange] = React.useState<readonly string[]>([tabId]);
  const selection = { tabs: tabsWith(markup), visible, onVisibleChange, activeTabPath, onActiveTabPathChange };
  return (
    <>
      <PanelChromeTabBar anchor={anchor as "top-right"} {...selection} />
      <Panel anchor={anchor as "top-right"} tabBarHost="chrome" {...selection} />
    </>
  );
}

function Phone() {
  const [visible, onVisibleChange] = React.useState(false);
  return (
    <Layout
      mobile
      navbar={<button type="button" id="open-panel" onClick={() => onVisibleChange(true)}>Panel</button>}
      canvas={<div role="application" tabIndex={0} />}
      mobilePanel={{ visible, onVisibleChange, tabs: tabsWith() }}
    />
  );
}

const sheet = () => document.querySelector<HTMLElement>('[data-slot="panel"]');
const tab = () => document.querySelector<HTMLButtonElement>(`[data-tab-id="${tabId}"]`)!;
const releases: (() => void)[] = [];
const claimed: string[] = [];
const viewport = vi.fn();
const onViewport = (event: KeyboardEvent) => { if (event.key === "Escape") viewport(); };

beforeEach(() => {
  Object.defineProperty(window, "innerWidth", { configurable: true, value: 960 });
  Element.prototype.scrollIntoView = () => {};
  claimed.length = 0;
  viewport.mockClear();
  for (const claimant of law.claimants) releases.push(registerEscapeSurfaceV1(claimant.rank, () => { claimed.push(claimant.id); return true; }));
  document.addEventListener("keydown", onViewport);
});
afterEach(() => {
  cleanup();
  for (const release of releases.splice(0)) release();
  document.removeEventListener("keydown", onViewport);
});

async function openByKeyboard(user: ReturnType<typeof userEvent.setup>, opener: () => HTMLElement, key: string) {
  opener().focus();
  await user.keyboard(key);
  await waitFor(() => expect(sheet()?.contains(document.activeElement) && document.activeElement !== opener()).toBe(true));
}

for (const [layout, Shell, opener] of [["desktop", Desktop, tab], ["phone", Phone, () => document.getElementById("open-panel")!]] as const)
  describe(`one Escape in the ${layout} layout`, () => {
    for (const key of ["{Enter}", " "]) {
      it(`closes the panel opened with ${key === " " ? "Space" : "Enter"}, returns the focus and leaves the shell alone`, async () => {
        const user = userEvent.setup();
        render(<Shell />);
        await openByKeyboard(user, opener, key);
        await user.keyboard("{Escape}");
        await waitFor(() => expect(sheet()).toBeNull());
        await waitFor(() => expect(document.activeElement).toBe(opener()));
        expect([claimed, viewport.mock.calls.length]).toEqual([[], 0]);
      });
    }
  });

describe("what takes the first Escape", () => {
  for (const row of law.first) {
    it(`${row.id} ${row.firstCloses ? "lets the panel close" : "keeps the panel open"}`, async () => {
      const user = userEvent.setup();
      render(<Desktop markup={row.markup} />);
      await openByKeyboard(user, tab, "{Enter}");
      (document.querySelector('[aria-label="extra"]') as HTMLElement).focus();
      await user.keyboard("{Escape}");
      await new Promise((resolve) => setTimeout(resolve, 50));
      expect(sheet() === null).toBe(row.firstCloses);
    });
  }
});
