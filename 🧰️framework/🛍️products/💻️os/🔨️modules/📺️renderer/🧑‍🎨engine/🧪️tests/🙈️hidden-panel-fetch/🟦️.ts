/** 🙈️ The hidden-panel fetch law: a `refresh-ui` pass asks the guest only for the app panels on screen (and the ones the shell reads while closed), and fetches a skipped one once it is shown.
 * @see ../../🧱️elements/🛠️ShellHelpers/🔄️ui-refresh/🟦️.ts
 */
import { describe, expect, it } from "vitest";
import type { UiDirtyScope } from "@semio-tech/framework";
import type { PanelTabNode } from "@semio-tech/ui-react";
import fixture from "../../🧱️elements/🛠️ShellHelpers/🧪️tests/🧫️fixtures/🙈️hidden-panel-fetch.json" with { type: "json" };
import { duePanelBodiesV1, holdHiddenPanelsV1, shownPanelTabIdsV1, type UiRefreshCache } from "../../🧱️elements/🛠️ShellHelpers/🔄️ui-refresh/🟦️.ts";

interface TabFixture {
  readonly id: string;
  readonly units?: readonly string[];
  readonly children?: readonly TabFixture[];
}

const node = (tab: TabFixture): PanelTabNode =>
  tab.children
    ? { kind: "branch", id: tab.id, name: tab.id, icon: () => null, children: tab.children.map(node) }
    : { kind: "leaf", id: tab.id, name: tab.id, icon: () => null, trees: (tab.units ?? [tab.id]).map((unit) => ({ id: `${unit}.tree`, tree: null as never })) };

const tabs = fixture.tabs as unknown as Readonly<Record<string, readonly TabFixture[]>>;
const leaf = (id: string) => ({ kind: { kind: "app" as const, id }, bodyKey: `app.${id}` });

describe("🙈️ hidden-panel refresh fetch", () => {
  for (const scenario of fixture.surfaces) {
    it(scenario.name, () => {
      const shown = shownPanelTabIdsV1(scenario.open.map((surface) => ({ visible: surface.visible, tabs: tabs[surface.surface]!.map(node), path: surface.path })));
      expect([...shown]).toEqual(scenario.shown);
    });
  }

  for (const scenario of fixture.passes) {
    it(scenario.name, () => {
      const leaves = ["outliner", "properties", "library", ...((scenario as { extra?: readonly string[] }).extra ?? [])].map(leaf);
      const cache: UiRefreshCache = new Map(scenario.cached.map((id) => [`panel:${id}`, { hash: "h", value: null }]));
      const held = new Map<string, string>();
      const fetched = holdHiddenPanelsV1(leaves, scenario.shown === null ? null : new Set(scenario.shown), scenario.scope as UiDirtyScope, cache, held);
      expect(fetched.map((entry) => entry.kind.id)).toEqual(scenario.fetched);
      expect([...held.keys()]).toEqual(scenario.held);
      expect(duePanelBodiesV1(new Set(scenario.held), held)).toEqual(scenario.held.map((id) => `app.${id}`));
    });
  }
});
