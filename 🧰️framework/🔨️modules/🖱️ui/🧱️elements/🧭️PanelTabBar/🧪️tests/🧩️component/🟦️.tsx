import * as React from "react";
import { afterEach, describe, expect, it } from "vitest";
import { cleanup, render, within } from "@testing-library/react";
import { UiI18nProvider, createShellI18nInstance } from "@semio-tech/ui-react/source";
import { PanelTabBar, singleTreeLeaf, type PanelTabNode } from "../../🟦️.tsx";

HTMLElement.prototype.scrollIntoView = () => {};
afterEach(cleanup);

const Stub = (): null => null;
const leaf = (id: string, name: string) => singleTreeLeaf({ id, icon: Stub, name, tree: { sections: [] } });
const tabs: PanelTabNode[] = [leaf("artifact", "Artifact"), { kind: "branch", id: "command", icon: Stub, name: "Command", children: [leaf("group-layout", "Layout"), leaf("group-artifact", "Artifact")] }];

describe("🗂️ PanelTabBar nested group tabs", () => {
  for (const [locale, name] of [["en", "Command groups"], ["de", "Gruppen von Command"]] as const) {
    it(`exposes a labelled tablist of tabs distinct from same-named root toggles in ${locale}`, () => {
      const view = render(<UiI18nProvider instance={createShellI18nInstance(locale)}><div className="semio-scope"><PanelTabBar variant="panel" tabs={tabs} activePath={["command", "group-artifact"]} onActivePathChange={() => {}} /></div></UiI18nProvider>);
      const list = view.getByRole("tablist", { name });
      const selected = within(list).getAllByRole("tab").map((tab) => [tab.textContent, tab.getAttribute("aria-selected")]);
      expect(selected).toEqual([["Layout", "false"], ["Artifact", "true"]]);
      expect(view.getAllByRole("button", { name: "Artifact" })).toHaveLength(1);
      expect(view.getAllByRole("button").map((button) => button.getAttribute("aria-pressed"))).toEqual(["false", "true"]);
    });
  }
});
