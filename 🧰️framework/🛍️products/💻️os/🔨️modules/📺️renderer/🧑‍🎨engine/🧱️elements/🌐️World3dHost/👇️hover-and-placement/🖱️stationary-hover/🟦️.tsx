import { useLayoutEffect, useMemo } from "../../../⚛️react-port/🟦️.ts";
import { useFrame, useThree } from "../../🎨️mesh-render/🟦️.tsx";
import { createWorldStationaryHoverV1 } from "./🟦️.ts";

/** 🎯️ Replays the renderer hover against committed scene geometry after a revision. */
export function WorldStationaryHoverV1({ revision, visuals, pointer }: { readonly revision: number; readonly visuals?: unknown; readonly pointer: { current: boolean } }) {
  const publication = useMemo(() => ({ revision, visuals }), [revision, visuals]);
  const refresh = useMemo(() => createWorldStationaryHoverV1(publication), []);
  const invalidate = useThree((state) => state.invalidate);
  useLayoutEffect(() => invalidate(), [invalidate, publication]);
  useFrame((state) => refresh(publication, pointer.current, () => {
    state.scene.updateMatrixWorld(true);
    state.camera.updateMatrixWorld();
    state.events.update?.();
  }));
  return null;
}

