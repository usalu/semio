import { GLB_MESH_FRAME_ROTATION_X } from "@semio-tech/framework/infinite/world/r3f";
import { useContext, useLayoutEffect, useMemo, useState, useSyncExternalStore } from "../../⚛️react-port/🟦️.ts";
import { KeptViewDocumentContext } from "../../💾️kept-view/🟦️.ts";
import { PendingPictureTargetContext } from "../../🛠️ShellHelpers/🫥️pending-picture/🟦️.tsx";
import { pendingMeshSlotV1 } from "../../🛠️ShellHelpers/🧊️pending-mesh/🟦️.ts";
import { openPendingWorldSurfaceV1 } from "./🟦️.ts";

const empty = () => null;
const ignore = () => () => {};

/** 🌐️ Follows the exact originating World window and detaches discarded decodes. */
export function usePendingWorldMeshV1() {
  const target = useContext(PendingPictureTargetContext);
  const keptDocument = useContext(KeptViewDocumentContext);
  const document = target?.document ?? keptDocument ?? undefined;
  const slot = useMemo(() => target && pendingMeshSlotV1({ ...target.owner, shell: target.shell, document }), [target, document]);
  const file = useSyncExternalStore(slot?.subscribe ?? ignore, slot?.read ?? empty, empty);
  const [loaded, setLoaded] = useState<{ file: File; surface: Awaited<ReturnType<typeof openPendingWorldSurfaceV1>> }>();
  useLayoutEffect(() => {
    setLoaded(undefined);
    if (!file) return;
    const controller = new AbortController();
    let surface: Awaited<ReturnType<typeof openPendingWorldSurfaceV1>> | undefined;
    void openPendingWorldSurfaceV1(file, controller.signal).then(result => {
      if (controller.signal.aborted) result.release();
      else {
        surface = result;
        setLoaded({ file, surface });
      }
    }).catch(() => {});
    return () => {
      controller.abort();
      surface?.release();
    };
  }, [file]);
  return loaded?.file === file ? loaded?.surface.scene : undefined;
}

export function PendingWorldMeshV1({ scene }: { scene: NonNullable<ReturnType<typeof usePendingWorldMeshV1>> }) {
  return <group rotation={[GLB_MESH_FRAME_ROTATION_X, 0, 0]}><primitive object={scene} dispose={null} /></group>;
}
