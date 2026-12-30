// @vitest-environment jsdom
/** 🪟️ Primary browser-actor intents use the surface identity of both base and additional windows. */
import { render, renderHook } from "@testing-library/react";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { Children, isValidElement, type ComponentProps, type ReactNode } from "react";
import { expect, it, vi } from "vitest";
import { InterpretedUiNode } from "../../../../🗣️Interpreter/🟦️.tsx";
import { EMPTY_APP_LABELS_OVERLAY } from "../../../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import { WindowFaultStatus } from "../../../🎚️shell-model/🟦️.tsx";
import { LostInstanceBody, useModeWindows } from "../🟦️.tsx";

type ModeWindowsPorts = Parameters<typeof useModeWindows>[0];
type WindowIntent = ComponentProps<typeof InterpretedUiNode>["onIntent"];

function findWindowIntent(children: ReactNode): WindowIntent | undefined {
  for (const child of Children.toArray(children)) {
    if (!isValidElement<ComponentProps<typeof InterpretedUiNode> & { children?: ReactNode }>(child)) continue;
    if (child.type === InterpretedUiNode) return child.props.onIntent;
    const intent = findWindowIntent(child.props.children);
    if (intent) return intent;
  }
  return undefined;
}

it("routes an additional primary window through the browser actor using its instance ID", async () => {
  const store = { getState: () => ({ root: null }) };
  const actor = { sessionInstanceId: 7, windows: new Map([["main", store], ["secondary", store]]) };
  const actorIntent = vi.fn();
  const shellIntent = vi.fn();
  const ports = {
    openDocumentSessionsRef: { current: new Map() }, loadedPlugins: [], localPrograms: [], hostMode: false,
    appLabelsOverlay: EMPTY_APP_LABELS_OVERLAY, uiTerminology: "native", uiLocale: "en",
    session: { pluginId: "puzzle", instanceId: 7, app: {
      id: "puzzle5d", controllerId: "puzzle", actions: [], utilities: [],
      windowKinds: [{ id: "main", label: "Main", bodyKey: "main", surfaceKind: "world3d", options: { engagement: { kind: "none" } } }],
    } },
    activeUtilityByWindowId: {}, actionPaneExpandedByWindowId: {}, actionPaneStagedArgsByKey: {}, actionPaneFoldedByWindowId: {},
    windowMeasuresByWindowId: {}, windowEngagementsByWindowId: {}, windowIconsById: {}, windowTitlesById: {}, windowUiByWindowId: {},
    commandSearchItems: [], searchWindows: new Map(),
    extraWindowInstances: [{ id: "secondary", windowKindId: "main", title: "Secondary" }],
    utilityGenerationFor: () => 0, windowTreeContext: () => null,
    currentBrowserActorUi: actor, currentDocumentRuntimeKey: "puzzle:runtime", onBrowserActorIntent: actorIntent, onIntentStable: shellIntent,
  } as unknown as ModeWindowsPorts;
  const { result } = renderHook(() => useModeWindows(ports));
  const secondary = result.current.modeWindows.find((window) => window.id === "secondary");
  expect(secondary).toBeDefined();
  const dispatchIntent = findWindowIntent(secondary?.children);
  expect(dispatchIntent).toBeTypeOf("function");
  const intent = { trigger: "activate", action: { scope: "app", name: "deleteSelection", version: 1 }, args: null } as Parameters<WindowIntent>[0];
  await dispatchIntent?.(intent);
  expect(actorIntent).toHaveBeenCalledExactlyOnceWith("puzzle:runtime", actor, "secondary", intent);
  expect(shellIntent).not.toHaveBeenCalled();
});

it("keeps the fault notice as a row of its own above the readable, inert body of a lost window", () => {
  const view = render(<div data-slot="window-dead-line-scroll"><WindowFaultStatus fault={{ class: "instance-lost", message: "actor-poll.terminal" }} /><LostInstanceBody lost><div data-ui-stack="hug" /></LostInstanceBody></div>);
  const [notice, body] = Array.from(view.container.firstElementChild!.children);
  expect(notice!.classList.contains("shrink-0")).toBe(true);
  expect(notice!.classList.contains("h-full") || notice!.classList.contains("min-h-0")).toBe(false);
  expect(body!.hasAttribute("inert")).toBe(true);
  expect(["flex", "flex-col", "flex-1", "min-h-0"].every((name) => body!.classList.contains(name))).toBe(true);
  expect(body!.matches('[data-slot="window-lost-body"]') && body!.firstElementChild!.matches('[data-ui-stack="hug"]')).toBe(true);
});

it("lays a lost body out by the same stacking rules as the window itself", () => {
  const css = readFileSync(resolve(__dirname, "../../../../../../../../../../🔨️modules/🖱️ui/🎨️styling/🖌️ui/🎨️.css"), "utf8");
  const childRules = css.split("\n").filter((line) => line.includes('> [data-ui-stack="hug"]:has'));
  expect(childRules.length).toBeGreaterThan(0);
  for (const rule of childRules) expect(rule).toContain(':is([data-slot="window-dead-line-scroll"], [data-slot="window-lost-body"])');
});

it("adds no element around the body of a living window", () => {
  const view = render(<div><LostInstanceBody lost={false}><span /></LostInstanceBody></div>);
  expect(view.container.firstElementChild!.firstElementChild!.tagName).toBe("SPAN");
});
