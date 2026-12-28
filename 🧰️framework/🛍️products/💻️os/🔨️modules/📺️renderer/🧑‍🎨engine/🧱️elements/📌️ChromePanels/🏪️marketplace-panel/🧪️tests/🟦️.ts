import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { Children, isValidElement, type ReactNode } from "react";
import { createAppExtensionsPanelTab, createFrameworkMarketplacePanelTab, createPluginGroupsPanelTab, type MarketplaceHostApi, type PluginGroupEntry, type PluginGroupResult } from "../🟦️.tsx";
import { shellLabelLocale, syncShellLabelLocale } from "../../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import groupFixtures from "./🔣️plugin-groups.json" with { type: "json" };
import scopes from "./app-extensions.json" with { type: "json" };
import fixture from "./🔣️.json" with { type: "json" };

test("Marketplace exposes exactly the extension controls the host can perform", () => {
  for (const row of fixture) {
    const toggleCalls: boolean[] = [], noop = () => {};
    const host = {
      plugins: [{pluginId:"host", label:"Host", sourceId:"fixture", status:"loaded", canUninstall:false}],
      extensions: [{extensionId:"bundle", label:"Bundle", extendsHost:"host", status:"loaded", enabled:false}],
      installPlugin: noop, uninstallPlugin: noop, reloadPlugin: noop,
      ...(row.extensionManagement ? {extensionManagement:{installFromUrl:noop, installFromFile:noop, remove:noop}} : {}),
      setExtensionEnabled: (_:string, enabled:boolean) => toggleCalls.push(enabled),
    } as MarketplaceHostApi;
    const tab = createFrameworkMarketplacePanelTab(() => host);
    if (tab.kind !== "leaf") throw Error("Marketplace requires a leaf");
    const source = tab.trees[0]!.tree;
    if (!("resolveTree" in source)) throw Error("Marketplace requires a host view");
    const tree = source.resolveTree(), controls = new Map<string, (() => void) | undefined>();
    const inspect = (node: ReactNode) => Children.forEach(node, child => {
      if (!isValidElement<{id?:string;children?:ReactNode;onClick?:()=>void}>(child)) return;
      const { id, children, onClick } = child.props;
      if (id?.startsWith("framework.marketplace.extension")) controls.set(id, onClick);
      inspect(children);
    });
    for (const section of tree.sections) for (const plugin of section.items ?? []) {
      inspect(plugin.control);
      for (const extension of plugin.items ?? []) inspect(extension.control);
    }
    expect([...controls.keys()].sort(), row.id).toEqual(row.controls);
    controls.get("framework.marketplace.extension.bundle.enable")?.();
    expect(toggleCalls).toEqual([true]);
  }
});

test("an app exposes only extensions for its own plugin", () => {
  for (const { activePlugin, expected } of scopes) {
    const extensions = ["draw", "edit"].map(id => ({
      extensionId: `${id}-extra`, extendsHost: id, label: id, status: "loaded" as const, enabled: true,
    }));
    const tab = createAppExtensionsPanelTab(activePlugin, { extensions, setExtensionEnabled: () => {} });
    expect(tab?.id ?? null).toBe(expected.length ? "framework.extensions" : null);
    if (tab?.kind !== "leaf") continue;
    const tree = tab.trees[0]!.tree;
    if (!("resolveTree" in tree)) throw Error("Expected an extension tree");
    expect(tree.resolveTree().sections.flatMap(section => (section.items ?? []).map(item => item.id))).toEqual(expected);
  }
});

test("Plugin groups route accessible load, unload, reload and cancel controls", async () => {
  const groups = groupFixtures.groups as readonly PluginGroupEntry[];
  const previous = shellLabelLocale();
  try {
    for (const locale of groupFixtures.cases) {
      syncShellLabelLocale(locale.locale as "en" | "de");
      await Promise.resolve();
      const calls: string[] = [];
      const read = (progress: { tag: string; completed: number; total: number } | null, result: PluginGroupResult | null, visible = groups) => {
        const tab = createPluginGroupsPanelTab(visible, (tag, action) => { calls.push(tag + ":" + action); }, progress, () => { calls.push("cancel"); }, result);
        if (tab.kind !== "leaf") throw Error("Plugin groups require a leaf");
        const tree = tab.trees[0]!.tree;
        if (!("resolveTree" in tree)) throw Error("Plugin groups require a live tree");
        const controls = new Map<string,{ readonly accessibleName?: string; readonly disabled?: boolean; readonly press?: () => void }>();
        const announcements: ReactNode[] = [];
        const inspect = (node: ReactNode): void => Children.forEach(node, child => {
          if (!isValidElement<{ id?: string; children?: ReactNode; role?: string; "aria-label"?: string; disabled?: boolean; onClick?: () => void }>(child)) return;
          const { id, children, role, "aria-label": accessibleName, disabled, onClick: press } = child.props;
          if (id) controls.set(id,{accessibleName,disabled,press});
          if (role === "status") announcements.push(children);
          inspect(children);
        });
        for (const section of tree.resolveTree().sections) {
          inspect(section.items?.[0]?.control);
        }
        return {controls,announcements};
      };
      const idle = read(null,null);
      expect(idle.announcements).toEqual(["",""]);
      for (const action of ["load","reload","unload"] as const) {
        const control=idle.controls.get("framework.plugin-groups.stdio."+action)!;
        expect(control.accessibleName).toBe(locale[action]+" · stdio");
        control.press!();
      }
      const running=read({tag:"stdio",completed:1,total:2},null);
      expect(running.announcements).toEqual([locale.progress,""]);
      expect(running.controls.get("framework.plugin-groups.video.load")?.disabled).toBe(true);
      const cancel=running.controls.get("framework.plugin-groups.stdio.cancel")!;
      expect(cancel.accessibleName).toBe(locale.cancel+" · stdio");
      cancel.press!();
      expect(calls).toEqual(["stdio:load","stdio:reload","stdio:unload","cancel"]);
      const settled = {tag:"stdio",completed:1,total:2,outcome:"cancelled",blocked:[]} as const;
      expect(read(null,settled).announcements).toEqual([locale.result,""]);
      const withoutTag = groups.filter(group => group.tag !== "stdio");
      const withdrawn = read({tag:"stdio",completed:1,total:2},null,withoutTag);
      expect(withdrawn.announcements).toContain(locale.progress);
      expect(withdrawn.controls.get("framework.plugin-groups.video.load")?.disabled).toBe(true);
      expect(withdrawn.controls.get("framework.plugin-groups.stdio.cancel")?.accessibleName).toBe(locale.cancel+" · stdio");
      withdrawn.controls.get("framework.plugin-groups.stdio.cancel")?.press?.();
      expect(calls.at(-1)).toBe("cancel");
      const retired = read(null,settled,withoutTag);
      expect(retired.announcements).toContain(locale.result);
      for (const action of ["load", "reload", "unload", "cancel"]) {
        expect(retired.controls.has("framework.plugin-groups.stdio."+action)).toBe(false);
      }
      expect(read(null,null,withoutTag).announcements).toEqual([""]);
    }
  } finally {
    if (previous === "en" || previous === "de") syncShellLabelLocale(previous);
  }
});

test("Plugin group, discovery and member rows have distinct identities", () => {
  using db = new Database(":memory:");
  const count = db.query("SELECT COUNT(*) AS rows, COUNT(DISTINCT value) AS distinctRows FROM json_each(?1)");
  for (const { tag, pluginIds } of groupFixtures.identifierCases) {
    const groups = [{ tag, members: pluginIds.map(pluginId => ({ pluginId, status: "available" as const })) }];
    const noop = () => {};
    const tab = createPluginGroupsPanelTab(groups, noop, null, noop,
      { tag, completed: 1, total: 1, outcome: "complete", blocked: [] },
      { state: "complete", refresh: noop, cancel: noop });
    if (tab.kind !== "leaf") throw Error("Plugin groups require a leaf");
    const tree = tab.trees[0]!.tree;
    if (!("resolveTree" in tree)) throw Error("Plugin groups require a live tree");
    const ids = tree.resolveTree().sections.flatMap(section => [section.id, ...(section.items ?? []).map(item => item.id)]);
    expect(ids).toHaveLength(5 + pluginIds.length);
    expect(count.get(JSON.stringify(ids))).toEqual({ rows: ids.length, distinctRows: ids.length });
  }
});
