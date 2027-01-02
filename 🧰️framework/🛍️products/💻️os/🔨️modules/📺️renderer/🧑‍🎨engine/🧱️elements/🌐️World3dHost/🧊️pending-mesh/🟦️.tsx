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
  const shell=target?.shell, plugin=target?.owner.plugin, app=target?.owner.app, instance=target?.owner.instance, window=target?.owner.window;
  const slot = useMemo(() => shell === undefined || plugin === undefined || app === undefined || instance === undefined || window === undefined ? null : pendingMeshSlotV1({ shell, plugin, app, instance, window, document }), [shell, plugin, app, instance, window, document]);
  const file = useSyncExternalStore(slot?.subscribe ?? ignore, slot?.read ?? empty, empty);
  const [loaded, setLoaded] = useState<{ slot: NonNullable<typeof slot>; file: File; surface: Awaited<ReturnType<typeof openPendingWorldSurfaceV1>> }>();
  useLayoutEffect(() => {
    setLoaded(undefined);
    if (!file || !slot) return;
    const controller = new AbortController();
    let surface: Awaited<ReturnType<typeof openPendingWorldSurfaceV1>> | undefined;
    void openPendingWorldSurfaceV1(file, controller.signal).then(result => {
      if (controller.signal.aborted) result.release();
      else {
        surface = result;
        setLoaded({ slot, file, surface });
      }
    }).catch(() => {});
    return () => {
      controller.abort();
      surface?.release();
    };
  }, [file, slot]);
  return loaded?.slot === slot && loaded.file === file ? loaded.surface.scene : undefined;
}

export function PendingWorldMeshV1({ scene }: { scene: NonNullable<ReturnType<typeof usePendingWorldMeshV1>> }) {
  return <group rotation={[GLB_MESH_FRAME_ROTATION_X, 0, 0]}><primitive object={scene} dispose={null} /></group>;
}
