/** 🎥️ Inside the canvas: reports the camera's heading and flies the orbit camera to a named view. */
import { useEffect, useRef } from "../../../⚛️react-port/🟦️.ts";
import type { Vector3 } from "@semio-tech/ui-react";
import type { WorldCameraState } from "@semio-tech/framework/infinite/world/r3f";
import { useFrame, useThree } from "../../../🌐️World3dHost/🎨️mesh-render/🟦️.tsx";
import { usePrefersReducedMotion } from "../../../🌐️World3dHost/⏯️tool-run-trace/🟦️.tsx";
import { worldViewFitShareV1 } from "../../../🌐️World3dHost/🔍️view-fit/🟦️.ts";
import { terrainFlightPose, terrainHeadingDegrees, terrainPose, terrainPosePosition, terrainViewPose, type TerrainCompassStore, type TerrainPose } from "../🟦️.ts";

export function WorldTerrainCompassFlight({ store, camera, onFlown }: { readonly store: TerrainCompassStore; readonly camera: WorldCameraState; readonly onFlown: (state: WorldCameraState) => void }): null {
  const { camera: rig, controls, invalidate } = useThree();
  const reducedMotion = usePrefersReducedMotion();
  const flight = useRef<{ readonly startedAt: number; readonly from: TerrainPose; readonly to: TerrainPose } | null>(null);
  const latest = useRef(camera);
  latest.current = camera;

  useEffect(() => store.pilot((view) => {
    const orbit = controls as { target: Vector3 } | null;
    const target: readonly [number, number, number] = orbit ? [orbit.target.x, orbit.target.y, orbit.target.z] : latest.current.target;
    const from = terrainPose([rig.position.x, rig.position.y, rig.position.z], target);
    flight.current = { startedAt: performance.now(), from, to: terrainViewPose(from, view) };
    invalidate();
  }), [store, controls, rig, invalidate]);

  useFrame(() => {
    const current = flight.current;
    if (current) {
      const share = worldViewFitShareV1(performance.now() - current.startedAt, reducedMotion);
      const pose = terrainFlightPose(current.from, current.to, share);
      const position = terrainPosePosition(pose);
      const orbit = controls as { target: Vector3; update?: () => void } | null;
      rig.position.set(...(position as [number, number, number]));
      orbit?.target.set(...(pose.target as [number, number, number]));
      if (orbit?.update) orbit.update();
      else rig.lookAt(...(pose.target as [number, number, number]));
      if (share < 1) invalidate();
      else {
        flight.current = null;
        onFlown({ ...latest.current, position: [...position] as [number, number, number], target: [...pose.target] as [number, number, number], zoom: rig.zoom });
      }
    }
    const matrix = rig.matrixWorld.elements;
    store.turn(terrainHeadingDegrees([-matrix[8]!, -matrix[9]!, -matrix[10]!], [matrix[4]!, matrix[5]!, matrix[6]!]));
  });
  return null;
}
