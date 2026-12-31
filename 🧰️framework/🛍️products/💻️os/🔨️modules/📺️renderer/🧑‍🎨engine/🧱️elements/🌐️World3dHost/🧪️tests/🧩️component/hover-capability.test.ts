import { act, cleanup, renderHook } from "@testing-library/react";
import { createElement, type ReactNode } from "react";
import { afterEach, expect, it, vi } from "vitest";
import { useHandleComponentHoverState } from "../../👇️hover-and-placement/🔸️handle-component-hover/🟦️.ts";
import { useActiveUtilityState } from "../../👇️hover-and-placement/🔶️active-utility/🟦️.ts";
import { allowsWorld3dHoverSync, World3dHoverSyncContext } from "../../🪟️window-view-store/🟦️.tsx";
import cases from "../🧫️fixtures/hover-capability.json";

afterEach(cleanup);
it.each(cases)("routes optional hover when declared=$declared domain=$domain", ({ declared, domain, expected }) => {
  const events: string[] = [];
  const app = { id: "remodel", windowKinds: [{ id: "remodeling-main", actions: declared ? [{ id: "setHover" }] : [] }] };
  const args = {
    interactionDomainId: domain, dispatch: (action: string) => events.push(action),
    dispatchComponentHover: () => events.push("component"), dispatchInstanceHover: () => events.push("instance"),
    selection: {}, setVoxelHoverOrigin: vi.fn(),
  } as unknown as Parameters<typeof useHandleComponentHoverState>[0];
  const wrapper = ({ children }: { children: ReactNode }) => createElement(World3dHoverSyncContext.Provider, { value: allowsWorld3dHoverSync(app) }, children);
  const hook = renderHook(() => useHandleComponentHoverState(args), { wrapper });
  act(() => {
    hook.result.current.handleComponentHover({ objectId: "mesh", mode: "face", id: 2 });
    hook.result.current.handleComponentHover(null);
  });
  expect(events).toEqual(expected);
});

it.each([false, true])("keeps instance hover paint local with publication enabled=%s", (enabled) => {
  const dispatchSettled = vi.fn();
  const host = document.createElement("div");
  const instances = [{ id: "mesh", meshId: "mesh" }];
  const core = {
    activeUtility: "select", interactionGranularity: "object", interactionDomainId: undefined, windowInstanceId: "model",
    selection: {}, selectionMode: "object", vortices: [], instances, instancesRef: { current: instances }, meshesRef: { current: [] },
    vorticesRef: { current: [] }, hoveredInstanceInteractionTargetRef: { current: null }, geometryRevisionRef: { current: { revision: 1 } }, hostRef: { current: host }, dispatchSettled,
  } as unknown as Parameters<typeof useActiveUtilityState>[0]["core"];
  const wrapper = ({ children }: { children: ReactNode }) => createElement(World3dHoverSyncContext.Provider, { value: enabled }, children);
  const hook = renderHook(() => useActiveUtilityState({ core }), { wrapper });
  act(() => { hook.result.current.handleInstancePointerMove("mesh"); hook.result.current.publishHoverPaint("mesh"); });
  expect(host.getAttribute("data-hover-paint-id")).toBe("mesh");
  expect(dispatchSettled).toHaveBeenCalledTimes(enabled ? 1 : 0);
  if (enabled) expect(dispatchSettled).toHaveBeenCalledWith("setHover", { objectId: "mesh", mode: "mesh", id: 0 });
});
