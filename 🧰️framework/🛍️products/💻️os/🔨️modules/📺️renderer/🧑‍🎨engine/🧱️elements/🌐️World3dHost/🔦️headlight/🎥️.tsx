/** 🔦️ The key light of a world without a sun: it follows the camera every frame. */
import { useMemo, useRef } from "../../⚛️react-port/🟦️.ts";
import { Vector3 } from "@semio-tech/ui-react";
import type { DirectionalLight } from "three";
import { useFrame } from "../🎨️mesh-render/🟦️.tsx";
import { world3dHeadlightPosition } from "./🟦️.ts";

export function WorldHeadlight({ intensity }: { readonly intensity: number }) {
  const light = useRef<DirectionalLight>(null);
  const [forward, up] = useMemo(() => [new Vector3(), new Vector3()] as const, []);
  useFrame(({ camera }) => {
    if (!light.current) return;
    camera.getWorldDirection(forward);
    up.set(0, 1, 0).applyQuaternion(camera.quaternion);
    light.current.position.set(...world3dHeadlightPosition([forward.x, forward.y, forward.z], [up.x, up.y, up.z]));
  });
  return <directionalLight ref={light} intensity={intensity} />;
}
