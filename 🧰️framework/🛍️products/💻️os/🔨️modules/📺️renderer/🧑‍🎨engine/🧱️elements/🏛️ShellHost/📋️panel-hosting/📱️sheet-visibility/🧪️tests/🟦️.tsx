/** 📱️ The phone's panel sheet as the shell wires it: Escape from any place inside closes it and gives the focus back to the button that opened it; a search box with text clears first. */
// @vitest-environment jsdom
import { cleanup, render, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import * as React from "react";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { Layout, type PanelTabNode } from "@semio-tech/ui-react";
import { mobileSheetVisibilityV1 } from "../🟦️.ts";
import law from "./🔣️.json" with { type: "json" };

const items = law.rows.map((id) => ({ id, label: id, control: <button type="button" data-row={id}>{id}</button> }));
const tabs: readonly PanelTabNode[] = law.tabs.map((tab) => ({ kind: "leaf", id: tab.id, icon: () => null, name: tab.name, trees: [{ id: `${tab.id}.tree`, tree: { sections: [{ id: "section", items }], search: true } }] }));

function Phone() {
  const [visible, setVisible] = React.useState(false);
  const sheet = mobileSheetVisibilityV1(visible, (action) => setVisible(action.value));
  return (
    <Layout
      mobile
      navbar={<button type="button" id="open-panel" onClick={() => sheet.onVisibleChange(true)}>Panel</button>}
      canvas={<div role="application" tabIndex={0} />}
      mobilePanel={{ ...sheet, tabs }}
    />
  );
}

const drawer = () => document.querySelector<HTMLElement>('[data-panel="mobilePanel"]');
const opener = () => document.getElementById("open-panel")!;
const places = {
  search: () => drawer()!.querySelector<HTMLInputElement>('input[type="search"]')!,
  row: () => drawer()!.querySelector<HTMLElement>("[data-row]")!,
  tab: () => drawer()!.querySelector<HTMLElement>("button[data-tab-id]")!,
};

beforeEach(() => {
  Object.defineProperty(window, "innerWidth", { configurable: true, value: 375 });
  Element.prototype.scrollIntoView = () => {};
});
afterEach(() => cleanup());

describe("Escape in the phone sheet", () => {
  for (const start of law.starts) {
    it(`from ${start.id} closes it with ${start.presses} press${start.presses > 1 ? "es" : ""} and returns the focus`, async () => {
      const user = userEvent.setup();
      render(<Phone />);
      opener().focus();
      await user.keyboard("{Enter}");
      await waitFor(() => expect(drawer()?.contains(document.activeElement)).toBe(true));
      const place = places[start.from as keyof typeof places]();
      expect(place, start.from).toBeTruthy();
      place.focus();
      if (start.text) await user.keyboard(start.text);
      for (let press = 1; press < start.presses; press++) {
        await user.keyboard("{Escape}");
        expect([drawer() !== null, (place as HTMLInputElement).value]).toEqual([true, ""]);
      }
      await user.keyboard("{Escape}");
      await waitFor(() => expect(drawer()).toBeNull());
      await waitFor(() => expect(document.activeElement).toBe(opener()));
    });
  }
});
