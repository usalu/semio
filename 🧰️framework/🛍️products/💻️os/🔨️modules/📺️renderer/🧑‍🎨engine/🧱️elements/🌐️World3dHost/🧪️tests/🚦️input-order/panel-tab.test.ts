/** 🗂️ A panel tab entry of the Window menu opens its panel in an app that runs on its own, without a space host. */
import { describe, expect, it } from "vitest";
import { handleSetActivePanelTabAction } from "../../../🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🔄️recovery-navigation-sync-and-panel-actions/🟦️.ts";

describe("panel tab", () => {
  it("opens the panel and leaves the space state alone", () => {
    const sent: unknown[] = [];
    const panelTabs = [{ group: "workbench", kind: { kind: "workbenchCategory" }, children: [] }] as never;
    const app = { controllerId: "app", panelTabs } as never;
    const open = (tabId: string) => handleSetActivePanelTabAction({
      hostApp: undefined,
      updateSpacePanel: () => sent.push("space"),
      mobile: false,
      dispatch: (action: { type: string }) => sent.push(action.type),
      session: { app, viewState: {} } as never,
      action: { controllerId: "app", action: "setActivePanelTab", args: { tabId } },
      refuse: (reason: string) => ({ reason }) as never,
      applied: () => "applied" as never,
    });
    expect([open("framework.category.workbench"), sent.splice(0)]).toEqual(["applied", ["SET_PANEL_PATH", "SET_PANEL_VISIBLE"]]);
    expect([open("nope"), sent]).toEqual([{ reason: "undeclared-action" }, []]);
  });
});
