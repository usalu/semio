/** ⚖️ The Conflicts settings tab lists the shortcuts two controls claim, says so when there is nothing, and names every shortcut uniquely; `lodash` groups the claims independently. */
// @vitest-environment jsdom
import { SHELL_KEYBINDINGS, formatKeybindingShortcut, type PanelTabLeaf, type TreePanelConfig } from "@semio-tech/ui-react";
import groupBy from "lodash/groupBy";
import { afterEach, describe, expect, it } from "vitest";
import { syncShellLabelLocale } from "../../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import type { SettingsHostApi } from "../../⚙️settings-general/🟦️.tsx";
import { settingsShortcutRowsV1 } from "../../⌨️settings-keybindings/🟦️.tsx";
import type { ConflictsHostApi } from "../../📱️settings-defaults-and-conflicts/🟦️.tsx";
import { createFrameworkSettingsPanelTab } from "../../🟦️.tsx";
import fixture from "./🔣️.json";

const settings = (locale: "en" | "de", overrides: Record<string, string>) =>
  ({ locks: {}, controlKeybindingLabel: () => null, shortcuts: { locale, overrides, query: "", setQuery: () => {}, appRows: fixture.rows.map((row) => ({ ...row, topic: "application", scope: "app", yields: false, contexts: [] })) } }) as unknown as SettingsHostApi;

const conflicts: ConflictsHostApi = { conflicts: [], locale: "en", selectedConflictId: null, kindLabel: () => "", messageText: () => "", onSelect: () => {}, onResolve: () => {}, currentDocumentText: "" };

function labels(locale: "en" | "de", overrides: Record<string, string>): string[] {
  const panel = createFrameworkSettingsPanelTab(() => settings(locale, overrides), undefined, () => conflicts);
  const leaf = panel.children.find((child): child is PanelTabLeaf => child.id === "framework.settings.conflicts")!;
  const source = leaf.trees[0]!.tree as { resolveTree(): TreePanelConfig };
  return source.resolveTree().sections!.flatMap((section) => (section.items ?? []).map((item) => String(item.label)));
}

afterEach(() => syncShellLabelLocale("en"));

describe("Conflicts settings tab", () => {
  for (const scenario of fixture.cases) {
    it(scenario.id, () => {
      const locale = scenario.locale as "en" | "de";
      syncShellLabelLocale(locale);
      const claimed = Object.values(groupBy(fixture.rows, (row) => (scenario.overrides as Record<string, string>)[row.controlId] ?? row.keys)).filter((group) => group.length > 1);
      const expected = scenario.expected.map((line) => line.replace(/^([^:]+):/, (_, chord: string) => `${formatKeybindingShortcut(chord)}:`));
      expect(claimed.length).toBe(scenario.id.startsWith("none") ? 0 : expected.length);
      expect(labels(locale, scenario.overrides as Record<string, string>)).toEqual(expected);
    });
  }
});

describe("shortcut names", () => {
  for (const locale of ["en", "de"] as const) {
    it(`names every shell shortcut differently in ${locale}`, () => {
      syncShellLabelLocale(locale);
      const names = settingsShortcutRowsV1(settings(locale, {})).filter((row) => row.controlId in SHELL_KEYBINDINGS && !row.controlId.startsWith("ui.shell.panelAnchor.")).map((row) => row.label[locale]);
      expect(Object.entries(groupBy(names)).filter(([, group]) => group.length > 1).map(([name]) => name)).toEqual([]);
    });
  }
});
