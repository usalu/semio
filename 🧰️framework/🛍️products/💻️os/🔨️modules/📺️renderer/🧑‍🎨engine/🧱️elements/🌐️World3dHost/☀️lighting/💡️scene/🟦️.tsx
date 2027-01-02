/** 💡️ The lights and the shadow-catching ground of a world canvas; while `frozen` (the camera moves) the shadow map stays as it is, since only the view changes. */
import { useLayoutEffect, useMemo, useRef } from "../../../⚛️react-port/🟦️.ts";
import { useThree } from "../../🎨️mesh-render/🟦️.tsx";
import { WorldHeadlight } from "../../🔦️headlight/🎥️.tsx";
import type { WorldBoundsV1 } from "../../🔍️view-fit/🟦️.ts";
import { applyWorld3dShadowFrustumV1, world3dGroundDatumV1, world3dShadowFrustumV1, type World3dLightRigV1, type World3dShadowLightV1 } from "../🟦️.ts";

const noRaycast = () => null;
/** 🔦️ The camera-following light of a sunless world, small enough that no face passes its albedo. */
const HEADLIGHT_SHARE = 0.09;
const UNIT_BOUNDS: WorldBoundsV1 = [[-1, -1, -1], [1, 1, 1]];

export function World3dLightingV1({ rig, bounds, shadows, mapSize, frozen }: {
  readonly rig: World3dLightRigV1;
  readonly bounds: WorldBoundsV1 | null;
  readonly shadows: boolean;
  readonly mapSize: number;
  readonly frozen: boolean;
}) {
  const keyRef = useRef<World3dShadowLightV1>(null);
  const gl = useThree((state) => state.gl);
  const invalidate = useThree((state) => state.invalidate);
  const cast = shadows && rig.shadow.enabled && rig.shadow.opacity > 0 && bounds !== null;
  const frustum = useMemo(() => (rig.key ? world3dShadowFrustumV1(bounds ?? UNIT_BOUNDS, rig.key.direction, world3dGroundDatumV1(bounds)) : null), [bounds, rig]);
  useLayoutEffect(() => {
    const light = keyRef.current;
    if (!light?.shadow || !frustum) return;
    applyWorld3dShadowFrustumV1(light, frustum, { mapSize, radius: rig.shadow.radius, opacity: rig.shadow.opacity });
    invalidate();
  }, [frustum, mapSize, rig, cast, invalidate]);
  useLayoutEffect(() => {
    if (!gl.shadowMap) return;
    gl.shadowMap.autoUpdate = !frozen;
    gl.shadowMap.needsUpdate = true;
    if (!frozen) invalidate();
  }, [gl, frozen, invalidate]);
  return (
    <>
      <ambientLight color={rig.ambient.color} intensity={rig.ambient.intensity} />
      <hemisphereLight color={rig.hemisphere.sky} groundColor={rig.hemisphere.ground} intensity={rig.hemisphere.intensity} position={[0, 0, 1]} />
      {rig.key ? <directionalLight ref={keyRef as never} color={rig.key.color} intensity={rig.key.intensity} position={rig.key.direction} castShadow={cast} /> : null}
      {rig.fills.map((light, at) => (
        <directionalLight key={at} color={light.color} intensity={light.intensity} position={light.direction} />
      ))}
      {rig.fills.length > 0 ? <WorldHeadlight intensity={HEADLIGHT_SHARE * Math.PI} /> : null}
      {cast && frustum ? (
        <mesh name="world3d-shadow-catcher" position={frustum.ground.center} receiveShadow raycast={noRaycast} userData={{ world3dShadowCatcher: true }}>
          <planeGeometry args={frustum.ground.size} />
          <shadowMaterial depthWrite={false} />
        </mesh>
      ) : null}
    </>
  );
}
