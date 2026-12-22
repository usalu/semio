/** 🎯️ The two chrome moves that need more than one store write: focusing a window and selecting a dock tab path. */
import { expect, test, vi } from "vitest";
import { ANCHORS } from "@semio-tech/ui-react";
import { focusAgentWindowV1, setAgentPanelPathV1, type AgentChromeV1 } from "../🟦️.ts";

const chromeOf = (overrides: Partial<Record<keyof AgentChromeV1, unknown>>) => {
  const anchors = Object.fromEntries(ANCHORS.map((anchor) => [anchor, []])) as Record<string, unknown[]>;
  anchors["top-left"] = [{ kind: "branch", id: "root", children: [{ kind: "leaf", id: "tab" }] }];
  const dispatch = vi.fn();
  const chrome = {
    dispatch, mountedWindowIds: () => new Set(["main"]), spawnedIds: () => [], spawnedApps: () => [],
    spawnedWorkspaces: { read: vi.fn(), replace: vi.fn() }, dock: { anchors }, mobile: false, mobilePanelTabs: [], focusBody: vi.fn(),
    ...overrides,
  } as unknown as AgentChromeV1;
  return { chrome, dispatch };
};

test("missing windows and unknown panel paths are refused", () => {
  const { chrome, dispatch } = chromeOf({});
  expect(focusAgentWindowV1(chrome, "missing")).toBe(false);
  expect(setAgentPanelPathV1(chrome, "top-left", ["wrong", "tab"])).toBe(false);
  expect(setAgentPanelPathV1(chrome, "top-right", ["root", "tab"])).toBe(false);
  expect(dispatch).not.toHaveBeenCalled();
  expect(setAgentPanelPathV1(chrome, "top-left", ["root", "tab"])).toBe(true);
  expect(dispatch).toHaveBeenCalledWith({ type: "SET_PANEL_PATH", anchor: "top-left", value: ["root", "tab"] });
  expect(focusAgentWindowV1(chrome, "main")).toBe(true);
  expect(dispatch).toHaveBeenCalledWith({ type: "SET_ACTIVE_WINDOW_ID", value: "main" });
});

test("mobile projects the addressed dock tab and focuses an auxiliary window", () => {
  const workspace = { generation: 1, layout: {}, windows: [{ id: "detail" }], nextWindowOrdinal: 2 };
  const replace = vi.fn();
  const { chrome, dispatch } = chromeOf({
    mobile: true, mobilePanelTabs: [{ kind: "branch", id: "mobile", children: [{ kind: "leaf", id: "tab" }] }],
    mountedWindowIds: () => new Set(["aux::detail", "aux::missing"]), spawnedIds: () => ["aux"], spawnedApps: () => [{ id: "aux" }],
    spawnedWorkspaces: { read: () => workspace, replace },
  });
  expect(setAgentPanelPathV1(chrome, "top-left", ["root", "tab"])).toBe(true);
  expect(dispatch).toHaveBeenCalledWith({ type: "SET_MOBILE_PANEL_PATH", value: ["mobile", "tab"] });
  expect(dispatch).toHaveBeenCalledWith({ type: "SET_MOBILE_PANEL_VISIBLE", value: true });
  expect(focusAgentWindowV1(chrome, "aux::missing")).toBe(false);
  expect(focusAgentWindowV1(chrome, "aux::detail")).toBe(true);
  expect(replace).toHaveBeenCalled();
});
