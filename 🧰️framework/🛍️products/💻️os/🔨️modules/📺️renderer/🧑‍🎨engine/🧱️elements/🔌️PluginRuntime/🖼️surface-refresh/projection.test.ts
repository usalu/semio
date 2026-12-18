import { expect, test } from "bun:test";
import type { PluginUiRefreshRequest } from "@semio-tech/framework";
import { retainedUiProjectionRequest, uiRefreshSectionTargets } from "./🟦️.ts";
import fixture from "./🧪️projection.json";

test("projects exact acknowledged mounted surfaces without adding guest-only form requests", () => {
  const viewState: PluginUiRefreshRequest["viewState"] = { activeModeId: "edit", locale: "en" };
  const request: PluginUiRefreshRequest = {
    viewState,
    windows: fixture.windowTargets,
    panels: fixture.panelTargets,
    measures: { hash: "old-measures" },
    forms: [{
      key: "form",
      contextWindowId: "model-right",
      bodyKey: "framework.action.form",
      stagedRequest: { locale: "en", args: {}, token: { action: "solid", generation: "1", revision: "initial", window: "model-right" } },
    }],
  };
  for (const row of fixture.cases) {
    const projection = retainedUiProjectionRequest(fixture.instanceId, request, row.published);
    expect(projection.viewState).toBe(viewState);
    expect(projection.windows).toEqual(fixture.windowTargets.filter(target => row.windows.includes(target.key)));
    expect(projection.panels).toEqual(fixture.panelTargets.filter(target => row.panels.includes(target.key)));
    expect(uiRefreshSectionTargets(projection).map(section => section.key)).toEqual(row.sections);
    expect(projection.forms).toBeUndefined();
  }
});
