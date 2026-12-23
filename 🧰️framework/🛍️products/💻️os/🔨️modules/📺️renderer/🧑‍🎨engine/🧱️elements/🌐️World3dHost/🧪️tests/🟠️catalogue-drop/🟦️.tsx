/** 🟠️ A 3D window consumes catalogue drags only; every other drop stays with the shell. */
import { renderHook } from "@testing-library/react";
import { expect, it, vi } from "vitest";
import { CATALOGUE_DRAG_MIME } from "@semio-tech/ui-react";
import { useCatalogueDragEnterState } from "../../👆️pointer-and-drop/🟠️catalogue-drag-enter/🟦️.ts";

it("leaves dropped OS files to the shell and takes a catalogue drag", () => {
  const ports = { scene: {}, catalogueDragEncodedRef: { current: null }, catalogueDragDepthRef: { current: 0 }, updateCatalogueDropPreviewAt: vi.fn(), commitCatalogueDropAt: vi.fn(), clearCatalogueDrop: vi.fn(), windowInstanceId: "scene", node: { controllerId: "studio", surfaceId: "scene" }, hostRef: { current: null } };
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
