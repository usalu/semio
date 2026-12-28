// @vitest-environment jsdom
/** 🪟️ Primary browser-actor intents use the surface identity of both base and additional windows. */
import { renderHook } from "@testing-library/react";
import { Children, isValidElement, type ComponentProps, type ReactNode } from "react";
import { expect, it, vi } from "vitest";
import { InterpretedUiNode } from "../../../../🗣️Interpreter/🟦️.tsx";
import { EMPTY_APP_LABELS_OVERLAY } from "../../../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import { useModeWindows } from "../🟦️.tsx";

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
