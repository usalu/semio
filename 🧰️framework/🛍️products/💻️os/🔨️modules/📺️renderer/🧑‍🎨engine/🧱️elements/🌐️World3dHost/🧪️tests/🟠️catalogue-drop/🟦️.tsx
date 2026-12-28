/** 🟠️ A 3D window consumes catalogue drags only; every other drop stays with the shell. */
import { renderHook } from "@testing-library/react";
import { expect, it, vi } from "vitest";
import { CATALOGUE_DRAG_MIME, catalogueTreeDragController } from "@semio-tech/ui-react";
import { useCatalogueDragEnterState } from "../../👆️pointer-and-drop/🟠️catalogue-drag-enter/🟦️.ts";

import { createShellScope, ShellScopeProvider } from "@semio-tech/ui/elements/ShellScope";
import { createMemoryStoragePort } from "@semio-tech/ui/modules/storage-port";
import transferFixture from "./ownership.json";

it("leaves dropped OS files to the shell and takes a catalogue drag", () => {
  const ports = { scene: {}, selection: { interactive: true }, catalogueDragEncodedRef: { current: null }, catalogueDragDepthRef: { current: 0 }, updateCatalogueDropPreviewAt: vi.fn(), commitCatalogueDropAt: vi.fn(), clearCatalogueDrop: vi.fn(), windowInstanceId: "scene", node: { controllerId: "studio", surfaceId: "scene" }, hostRef: { current: null } };
  const { result, unmount } = renderHook(() => useCatalogueDragEnterState(ports as never));
  const drop = (type: string) => {
    const event = { preventDefault: vi.fn(), clientX: 1, clientY: 2, dataTransfer: { types: [type], getData: () => "payload" } };
    result.current.onCatalogueDrop(event as never);
    return event.preventDefault;
  };
  expect(drop("Files")).not.toHaveBeenCalled();
  expect(ports.commitCatalogueDropAt).not.toHaveBeenCalled();
  expect(drop(CATALOGUE_DRAG_MIME)).toHaveBeenCalledOnce();
  expect(ports.commitCatalogueDropAt).toHaveBeenCalledWith(1, 2, "payload");
  unmount();
});

it("keeps catalogue transfer and the exact releasing pointer with the source shell", () => {
  const shells = transferFixture.shells.map(shellId => createShellScope({ shellId, storage: createMemoryStoragePort(), initialLocale: "en" }));
  const hosts = shells.map(scope => {
    const host = document.createElement("div");
    document.body.append(host);
    const rect = DOMRect.fromRect({ x: 0, y: 0, width: 100, height: 100 });
    vi.spyOn(host, "getBoundingClientRect").mockReturnValue(rect);
    const ports = { scene: {}, selection: { interactive: true }, previewChannel: {}, catalogueDragEncodedRef: { current: null }, catalogueDragDepthRef: { current: 0 }, updateCatalogueDropPreviewAt: vi.fn(), commitCatalogueDropAt: vi.fn(), clearCatalogueDrop: vi.fn(), windowInstanceId: "scene", node: { controllerId: "studio", surfaceId: "scene" }, hostRef: { current: host } };
    const hook = renderHook(() => useCatalogueDragEnterState(ports as never), { wrapper: ({ children }) => <ShellScopeProvider scope={scope}>{children}</ShellScopeProvider> });
    return { hook, host, ports };
  });
  const drag = catalogueTreeDragController();
  const encoded = JSON.stringify(transferFixture.payload);
  const event = (type: string, pointerId: number) => {
    const e = new MouseEvent(type, { bubbles: true, clientX: transferFixture.point[0], clientY: transferFixture.point[1], button: 0 });
    Object.defineProperty(e, "pointerId", { value: pointerId });
    return e as PointerEvent;
  };
  const expected = transferFixture.expected;
  try {
    drag.pointerPaletteDrag!.begin(encoded, [CATALOGUE_DRAG_MIME], transferFixture.ids.owner, shells[0].rootRef);
    window.dispatchEvent(event("pointermove", transferFixture.ids.unrelated));
    window.dispatchEvent(event("pointermove", transferFixture.ids.owner));
    expect(hosts[0].ports.updateCatalogueDropPreviewAt).toHaveBeenCalledTimes(expected.sourcePreviews);
    expect(hosts[1].ports.updateCatalogueDropPreviewAt).toHaveBeenCalledTimes(expected.foreignPreviews);
    window.dispatchEvent(event("pointerup", transferFixture.ids.unrelated));
    expect(hosts[0].ports.commitCatalogueDropAt).toHaveBeenCalledTimes(expected.unrelatedCommits);
    const release = event("pointerup", transferFixture.ids.owner);
    drag.onDragEnd!({ pointerRelease: release } as Parameters<NonNullable<typeof drag.onDragEnd>>[0]);
    window.dispatchEvent(release);
    expect(hosts[0].ports.commitCatalogueDropAt).toHaveBeenCalledTimes(expected.sourceCommits);
    expect(hosts[0].ports.commitCatalogueDropAt).toHaveBeenCalledWith(...transferFixture.point, encoded);
    expect(hosts[1].ports.commitCatalogueDropAt).toHaveBeenCalledTimes(expected.foreignCommits);
  } finally {
    drag.pointerPaletteDrag!.cancel();
    for (const { hook, host } of hosts) {
      hook.unmount();
      host.remove();
    }
  }
});
