import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { useSearchItems } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📋️panel-hosting/🔸️search-items/🟦️.tsx";
import cases from "./export-command-cases.json";
import routes from "./media-command-route.json";
import { commandRoutesThroughInputFunnelV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🔩️plumbing/🔀️example-switching/🟦️.ts";
import { isShellMediaExportV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📨️program-invocation/🟦️.ts";

test("search executes metadata-only commands and stages visible arguments", () => {
  for (const row of cases) {
    const actions: unknown[] = [], commands: unknown[] = [];
    const address = { owner: { app: { pluginId: "stdio-pdf", appId: "editor" } }, commandId: "exportMediaFile" };
    let selected: (() => void) | undefined, label = "";
    function Probe() {
      const { searchItems } = useSearchItems({ session: { app: { panelTabs: [], windowKinds: [], controllerId: "editor" } }, appLabelsOverlay: {}, uiTerminology: "native", uiLocale: "en", onAction: () => {}, dispatch: (value: unknown) => actions.push(value), resolvedCommands: [{ address, definition: { id: "exportMediaFile", label: "Export PDF File", category: "transfer", inPalette: true, args: row.args, keybindings: [] } }], mobile: false, onCommand: (value: unknown) => commands.push(value), hostMode: false, panel: null, spacePrograms: [], loadedPlugins: [], spawnProgram: async () => {}, hostControllerId: "", activeWindowId: "", handleTemplateDrop: () => {}, mountedWindowIdsRef: { current: [] } } as never);
      const item = searchItems.find(entry => entry.id.endsWith("exportMediaFile"));
      selected = item?.onSelect; label = item?.label ?? ""; return null;
    }
    renderToStaticMarkup(createElement(Probe));
    expect(selected, row.name).toBeDefined(); selected!();
    expect(label.endsWith("…"), row.name).toBe(row.staged);
    expect(commands.length, row.name).toBe(row.staged ? 0 : 1);
    expect(actions.some((value: any) => value.type === "SET_COMMAND_EXPANDED"), row.name).toBe(row.staged);
  }
});


test("PDF descriptor exposes the localized native export command",()=>{
  const descriptor = JSON.parse(readFileSync(resolve(import.meta.dir, "../../../../../../../🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/📘️pdf/🧩️component/🔣️.json"), "utf8"));
  const app = descriptor.manifest.apps.find((item: any) => item.id === "s.stdio.pdf@1.7/*#editor");
  const commands = app.commands.filter((item: any) => item.id === "exportMediaFile");
  expect(commands).toHaveLength(1);
  expect(commands[0].inPalette).toBe(true);
  expect(commands[0].kind).toBe("shell");
  expect(commands[0].label.native).toEqual({ en: "Export PDF File", de: "PDF-Datei exportieren" });
  expect(commands[0].semantics.audience).toBe("chrome");
  expect(commands[0].args.find((arg: any) => arg.id === "outputPort").default).toBe("artifact:native");
});


test("shell-owned media commands enter the guarded input funnel",()=>{
 for(const row of routes) expect(commandRoutesThroughInputFunnelV1(row.id) || isShellMediaExportV1(row.id),row.id).toBe(row.throughFunnel);
});
