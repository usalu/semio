/** 🌘️ Occludes the screen frames of the canvas's scene, whoever draws them (the canvas itself or the view gizmo's overlay); frames drawn into a target, as of a curved projection, stay as they are. It never takes over the render loop. */
import { useEffect, useRef } from "../../../⚛️react-port/🟦️.ts";
import { useThree } from "../../🎨️mesh-render/🟦️.tsx";
import { watchWorldContext } from "../../🌤️view-environment/🟦️.ts";
import { createWorld3dAmbientOcclusionPassV1, createWorld3dStillnessV1, type World3dOcclusionRendererV1 } from "../🟦️.ts";

type AfterRender = (renderer: World3dOcclusionRendererV1, scene: object, camera: Parameters<ReturnType<typeof createWorld3dStillnessV1>["observe"]>[0]) => void;

export function World3dAmbientOcclusion({ radius, moving }: { readonly radius: number; readonly moving: boolean }) {
  const scene = useThree((state) => state.scene) as unknown as { onAfterRender: AfterRender };
  const gl = useThree((state) => state.gl);
  const invalidate = useThree((state) => state.invalidate);
  const frame = useRef({ radius, moving });
  frame.current = { radius, moving };
  useEffect(() => {
    const pass = createWorld3dAmbientOcclusionPassV1();
    const stillness = createWorld3dStillnessV1(() => invalidate());
    const earlier = scene.onAfterRender;
    let applying = false;
    let contextLost = gl.getContext().isContextLost();
    const unwatch = watchWorldContext(gl.domElement, lost => {
      contextLost = lost;
      if (lost) {
        stillness.dispose();
        pass.dispose();
      } else invalidate();
    });
    scene.onAfterRender = function (this: object, ...args) {
      earlier.apply(this, args);
      const [renderer, drawn, camera] = args;
      if (contextLost || applying || renderer.getRenderTarget() !== null || !stillness.observe(camera, frame.current.moving) || !(frame.current.radius > 0)) return;
      applying = true;
      try {
        pass.apply(renderer, drawn, camera, frame.current.radius);
      } finally {
        applying = false;
      }
    };
    return () => {
      unwatch();
      scene.onAfterRender = earlier;
      stillness.dispose();
      pass.dispose();
      invalidate();
    };
  }, [gl, scene, invalidate]);
  useEffect(() => void invalidate(), [radius, moving, invalidate]);
  return null;
}
