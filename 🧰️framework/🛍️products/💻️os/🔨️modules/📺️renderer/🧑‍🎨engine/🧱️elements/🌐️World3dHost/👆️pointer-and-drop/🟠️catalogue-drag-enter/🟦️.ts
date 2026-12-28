/** 🟠️ The catalogue drag enter phase of useWorldPointerAndDrop. */
import { usePreviewChannel } from "../../../🛠️ShellHelpers/👻️preview-peers/🟦️.ts";
import { useCallback, useEffect, useRef, type DragEvent } from "../../../⚛️react-port/🟦️.ts";
import { CATALOGUE_DRAG_MIME, useCatalogueDrag } from "@semio-tech/ui-react";
import { clientPointOverHost } from "../../🔗️instance-selection/🟦️.ts";
import { catalogueHostOwnsPoint, parsePuzzle3dCatalogueDragPayload, registerWorldCatalogueDropHost, worldCatalogueDropHostContainsPoint } from "../../🗂️catalogue-drop/🟦️.tsx";
import type { useActiveUtilityState } from "../🔶️active-utility/🟦️.ts";
import type { useHandlePointerUpState } from "../🔸️handle-pointer-up/🟦️.ts";

/** 🟡 Builds onCatalogueDragEnter, onCatalogueDragLeave, onCatalogueDragOver, onCatalogueDrop of useWorldPointerAndDrop. */
export function useCatalogueDragEnterState({ scene: sourceScene, selection, catalogueDragEncodedRef, catalogueDragDepthRef, updateCatalogueDropPreviewAt, commitCatalogueDropAt, clearCatalogueDrop, windowInstanceId, node, hostRef }: Pick<ReturnType<typeof useActiveUtilityState>, "scene" | "selection" | "catalogueDragEncodedRef" | "catalogueDragDepthRef" | "windowInstanceId" | "node" | "hostRef"> & Pick<ReturnType<typeof useHandlePointerUpState>, "updateCatalogueDropPreviewAt" | "commitCatalogueDropAt" | "clearCatalogueDrop">) {
  const scene = selection.interactive === false ? null : sourceScene;
  const transfer = useCatalogueDrag();
  const previewChannel = usePreviewChannel(node.controllerId);
  const pointerDrag = useRef<number | null>(null);
  const onCatalogueDragEnter = useCallback(
    (event: DragEvent<HTMLDivElement>) => {
      if (!scene || !transfer.acceptsNative()) return;
      if (!event.dataTransfer.types.includes(CATALOGUE_DRAG_MIME) && !transfer.payload()) return;
      event.preventDefault();
      const encoded = transfer.payload();
      if (encoded) catalogueDragEncodedRef.current = encoded;
      catalogueDragDepthRef.current += 1;
      updateCatalogueDropPreviewAt(event.clientX, event.clientY);
    },
    [transfer, scene, updateCatalogueDropPreviewAt],
  );

  const onCatalogueDragLeave = useCallback(
    (event: DragEvent<HTMLDivElement>) => {
      if (!scene || !transfer.acceptsNative()) return;
      catalogueDragDepthRef.current = Math.max(0, catalogueDragDepthRef.current - 1);
      if (event.relatedTarget instanceof Node && event.currentTarget.contains(event.relatedTarget)) return;
      if (!worldCatalogueDropHostContainsPoint(previewChannel, event.clientX, event.clientY)) clearCatalogueDrop();
    },
    [transfer, clearCatalogueDrop, previewChannel, scene],
  );

  const onCatalogueDragOver = useCallback(
    (event: DragEvent<HTMLDivElement>) => {
      if (!scene || !transfer.acceptsNative()) return;
      if (!event.dataTransfer.types.includes(CATALOGUE_DRAG_MIME) && !transfer.payload()) return;
      const encoded = transfer.payload();
      if (!parsePuzzle3dCatalogueDragPayload(encoded) && !event.dataTransfer.types.includes(CATALOGUE_DRAG_MIME)) return;
      event.preventDefault();
      event.dataTransfer.dropEffect = "copy";
      if (encoded) catalogueDragEncodedRef.current = encoded;
      updateCatalogueDropPreviewAt(event.clientX, event.clientY);
    },
    [transfer, scene, updateCatalogueDropPreviewAt],
  );

  const onCatalogueDrop = useCallback(
    (event: DragEvent<HTMLDivElement>) => {
      if (!transfer.acceptsNative() || !scene || (!event.dataTransfer.types.includes(CATALOGUE_DRAG_MIME) && !transfer.payload())) return;
      event.preventDefault();
      const encoded = event.dataTransfer.getData(CATALOGUE_DRAG_MIME) || transfer.payload() || catalogueDragEncodedRef.current;
      commitCatalogueDropAt(event.clientX, event.clientY, encoded);
      clearCatalogueDrop();
    },
    [transfer, clearCatalogueDrop, commitCatalogueDropAt, scene],
  );

  useEffect(() => {
    if (!scene) return;
    const hostId = windowInstanceId ?? node.surfaceId;
    return registerWorldCatalogueDropHost(previewChannel, hostId, (clientX, clientY) => {
      const host = hostRef.current;
      if (!host) return false;
      return clientPointOverHost(clientX, clientY, host.getBoundingClientRect()) && catalogueHostOwnsPoint(host, clientX, clientY);
    });
  }, [previewChannel, node.surfaceId, windowInstanceId, scene]);

  useEffect(() => {
    if (!scene) return;
    const onWindowDragOver = (event: globalThis.DragEvent) => {
      if (!transfer.acceptsNative()) return;
      if (!transfer.payload() && !event.dataTransfer?.types.includes(CATALOGUE_DRAG_MIME)) return;
      if (!parsePuzzle3dCatalogueDragPayload(transfer.payload()) && !event.dataTransfer?.types.includes(CATALOGUE_DRAG_MIME)) return;
      event.preventDefault();
      const encoded = transfer.payload();
      if (encoded) catalogueDragEncodedRef.current = encoded;
      updateCatalogueDropPreviewAt(event.clientX, event.clientY);
    };

    const onPointerMove = (event: PointerEvent) => {
      const data = transfer.pointer(event);
      if (!data || !parsePuzzle3dCatalogueDragPayload(data.payload)) return;
      pointerDrag.current = event.pointerId;
      updateCatalogueDropPreviewAt(event.clientX, event.clientY);
    };

    const onPointerUp = (event: PointerEvent) => {
      if (event.button !== 0) return;
      const encoded = transfer.pointer(event)?.payload;
      if (!encoded) return;
      pointerDrag.current = null;
      if (!parsePuzzle3dCatalogueDragPayload(encoded)) return;
      const host = hostRef.current;
      if (!host) return;
      const rect = host.getBoundingClientRect();
      if (clientPointOverHost(event.clientX, event.clientY, rect) && catalogueHostOwnsPoint(host, event.clientX, event.clientY)) {
        commitCatalogueDropAt(event.clientX, event.clientY, encoded);
        clearCatalogueDrop();
        return;
      }
      if (!worldCatalogueDropHostContainsPoint(previewChannel, event.clientX, event.clientY)) clearCatalogueDrop();
    };

    const onPointerCancel = (event: PointerEvent) => {
      if (pointerDrag.current !== event.pointerId) return;
      pointerDrag.current = null;
      clearCatalogueDrop();
    };

    const unsubscribe = transfer.onCancel(() => {
      pointerDrag.current = null;
      clearCatalogueDrop();
    });
    window.addEventListener("dragover", onWindowDragOver, true);
    window.addEventListener("pointermove", onPointerMove);
    window.addEventListener("pointerup", onPointerUp, true);
    window.addEventListener("pointercancel", onPointerCancel, true);
    return () => {
      unsubscribe();
      window.removeEventListener("dragover", onWindowDragOver, true);
      window.removeEventListener("pointermove", onPointerMove);
      window.removeEventListener("pointerup", onPointerUp, true);
      window.removeEventListener("pointercancel", onPointerCancel, true);
    };
  }, [transfer, clearCatalogueDrop, commitCatalogueDropAt, previewChannel, updateCatalogueDropPreviewAt, scene]);
  return { onCatalogueDragEnter, onCatalogueDragLeave, onCatalogueDragOver, onCatalogueDrop };
}
