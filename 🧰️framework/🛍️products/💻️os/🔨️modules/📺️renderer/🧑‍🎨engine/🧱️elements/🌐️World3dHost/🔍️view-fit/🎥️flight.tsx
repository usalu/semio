/** 🎥️ Answers Shift+1 and Shift+2 inside the world canvas and flies the orbit camera to the asked bounds. */
import { useEffect, useRef, type RefObject } from "../../⚛️react-port/🟦️.ts";
import { Box3, Group, Vector3 } from "@semio-tech/ui-react";
import { useFrame, useThree } from "../🎨️mesh-render/🟦️.tsx";
import { usePrefersReducedMotion } from "../../⏯️tool-run-trace/🟦️.tsx";
import { canvasFitKeyScopeV1 } from "../../📐️Canvas2dHost/🧭️navigation/🟦️.ts";
import { fitCameraFromBounds, world3dBoundsRadius, WORLD3D_FRAME_BOUNDS_MARGIN, type WorldInstanceRecord, type WorldMeshRecord, type WorldParsedCameraState, type WorldVortexRecord } from "../🔭️scene-schema/🟦️.ts";
import { worldFitBoundsV1, worldMarkerFitBoundsV1, worldViewFitShareV1, type WorldBoundsV1 } from "./🟦️.ts";
import type { WorldCameraState } from "@semio-tech/framework/infinite/world/r3f";
import { worldDrawnScene } from "../🧱️instance-layers/🔲️drawn-scene/🟦️.ts";

type Flight = { startedAt: number; readonly from: WorldCameraState; readonly to: WorldCameraState };

export function WorldViewFit({ keyBound, hostRef, groupRef, instances, meshes, selectedIds, markers, camera, onFitted, fitRef }: {
  readonly keyBound: (event: KeyboardEvent) => boolean;
  readonly hostRef: RefObject<HTMLDivElement | null>;
  readonly groupRef: RefObject<Group | null>;
  readonly instances: readonly WorldInstanceRecord[];
  readonly meshes: readonly WorldMeshRecord[];
  readonly selectedIds: readonly string[];
  readonly markers: readonly WorldVortexRecord[];
  readonly camera: WorldParsedCameraState;
  readonly onFitted: (state: WorldCameraState) => void;
  /** 🔍️ Receives the fit the keys run, so the context menu runs the same one. */
  readonly fitRef: { current: ((scope: "all" | "selection") => boolean) | null };
}): null {
  const { camera: rig, controls, invalidate } = useThree();
  const reducedMotion = usePrefersReducedMotion();
  const flight = useRef<Flight | null>(null);
  const latest = useRef({ instances, meshes, selectedIds, markers, camera });
  latest.current = { instances, meshes, selectedIds, markers, camera };
  useEffect(() => {
    const fit = (scope: "all" | "selection"): boolean => {
      const now = latest.current;
      const selected = new Set([...now.selectedIds, ...now.instances.filter((instance) => instance.selected).map((instance) => instance.id)]);
      const drawn = scope === "all" && groupRef.current ? new Box3().setFromObject(groupRef.current) : null;
      let bounds: WorldBoundsV1 | null = null;
      if (drawn && !drawn.isEmpty()) bounds = [[drawn.min.x, drawn.min.y, drawn.min.z], [drawn.max.x, drawn.max.y, drawn.max.z]];
      else {
        const posed = worldDrawnScene(groupRef.current, now.instances, now.meshes);
        bounds = worldFitBoundsV1(posed.instances, posed.meshes, scope === "selection" ? selected : null);
        if (scope === "selection") bounds = worldMarkerFitBoundsV1(now.markers, selected, bounds);
      }
      if (!bounds) return false;
      const [minimum, maximum] = bounds;
      const center: [number, number, number] = [(minimum[0] + maximum[0]) / 2, (minimum[1] + maximum[1]) / 2, (minimum[2] + maximum[2]) / 2];
      const orbit = controls as { target: Vector3 } | null;
      const from = { position: [rig.position.x, rig.position.y, rig.position.z], target: orbit ? [orbit.target.x, orbit.target.y, orbit.target.z] : now.camera.target, zoom: rig.zoom } as WorldCameraState;
      const fitted = fitCameraFromBounds(center, Math.max(world3dBoundsRadius(minimum, maximum), 0.5), { ...now.camera, ...from }, WORLD3D_FRAME_BOUNDS_MARGIN, (rig as { aspect?: number }).aspect ?? 1);
      flight.current = { startedAt: performance.now(), from, to: { ...now.camera, position: fitted.position, target: fitted.target, zoom: fitted.zoom } };
      invalidate();
      return true;
    };
    const onKey = (event: KeyboardEvent) => {
      const scope = canvasFitKeyScopeV1(event, hostRef.current);
      if (scope && !keyBound(event) && fit(scope)) event.preventDefault();
    };
    fitRef.current = fit;
    document.addEventListener("keydown", onKey);
    return () => {
      fitRef.current = null;
      document.removeEventListener("keydown", onKey);
    };
  }, [controls, fitRef, groupRef, hostRef, invalidate, keyBound, rig]);
  useFrame(() => {
    const current = flight.current;
    if (!current) return;
    const share = worldViewFitShareV1(performance.now() - current.startedAt, reducedMotion);
    const mix = (from: readonly number[], to: readonly number[]) => [0, 1, 2].map((axis) => from[axis]! + (to[axis]! - from[axis]!) * share) as [number, number, number];
    const orbit = controls as { target: Vector3; update?: () => void } | null;
    const target = mix(current.from.target, current.to.target);
    orbit?.target.set(...target);
    rig.position.set(...mix(current.from.position, current.to.position));
    rig.zoom = current.from.zoom! + (current.to.zoom! - current.from.zoom!) * share;
    rig.updateProjectionMatrix();
    if (orbit?.update) orbit.update();
    else rig.lookAt(...target);
    if (share < 1) return invalidate();
    flight.current = null;
    onFitted(current.to);
  });
  return null;
}
