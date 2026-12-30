/** 🌤️ The view options inside the canvas (image-based light, tone mapping and exposure, context watch) and the canvas
 * fault message outside it.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | World3dHost}; the pure parsing lives in {@link ./🟦️.ts}.
 */
import { useLayoutEffect } from "../../⚛️react-port/🟦️.ts";
import { ACESFilmicToneMapping, AgXToneMapping, NeutralToneMapping, NoToneMapping, PMREMGenerator, type ToneMapping, type WebGLRenderer } from "@semio-tech/ui-react";
import { useThree } from "../🎨️mesh-render/🟦️.tsx";
import { watchWorldContext, worldCanvasMessage, type WorldCanvasFault, type WorldViewOptions } from "./🟦️.ts";
import { worldLightingScene, type WorldImageLighting } from "./🏞️lighting-scenes/🟦️.ts";

const TONE_MAPPINGS: Readonly<Record<NonNullable<WorldViewOptions["toneMapping"]>, ToneMapping>> = { none: NoToneMapping, aces: ACESFilmicToneMapping, agx: AgXToneMapping, neutral: NeutralToneMapping };

/** 📡️ Follows the active canvas context and detaches its listeners when it changes. */
export function WorldContextWatch({ onChange }: { readonly onChange: (lost: boolean) => void }): null {
  const canvas = useThree((state) => state.gl.domElement);
  useLayoutEffect(() => watchWorldContext(canvas, onChange), [canvas, onChange]);
  return null;
}

/** 💡️ Prefilters the chosen room or sky into the scene's environment; `generation` rebuilds it after a restored context. */
export function WorldImageLight({ lighting, generation }: { readonly lighting: WorldImageLighting; readonly generation: number }): null {
  const gl = useThree((state) => state.gl) as WebGLRenderer;
  const scene = useThree((state) => state.scene);
  const invalidate = useThree((state) => state.invalidate);
  useLayoutEffect(() => {
    if (gl.getContext().isContextLost()) return;
    const generator = new PMREMGenerator(gl);
    const source = worldLightingScene(lighting);
    const target = generator.fromScene(source.scene, 0.04);
    const previous = scene.environment;
    scene.environment = target.texture;
    source.dispose();
    generator.dispose();
    let retired = false;
    const retire = () => {
      if (retired) return;
      retired = true;
      if (scene.environment === target.texture) scene.environment = previous;
      target.dispose();
    };
    const unwatch = watchWorldContext(gl.domElement, lost => { if (lost) retire(); });
    invalidate();
    return () => {
      unwatch();
      retire();
      invalidate();
    };
  }, [generation, gl, invalidate, lighting, scene]);
  return null;
}

/** 🎞️ Tone mapping and exposure while the options name them; the renderer's own values return afterwards. */
export function WorldToneMapping({ toneMapping, exposure }: Pick<WorldViewOptions, "toneMapping" | "exposure">): null {
  const gl = useThree((state) => state.gl) as WebGLRenderer;
  const invalidate = useThree((state) => state.invalidate);
  useLayoutEffect(() => {
    const held = { toneMapping: gl.toneMapping, exposure: gl.toneMappingExposure };
    if (toneMapping) gl.toneMapping = TONE_MAPPINGS[toneMapping];
    if (exposure !== undefined) gl.toneMappingExposure = exposure;
    invalidate();
    return () => {
      gl.toneMapping = held.toneMapping;
      gl.toneMappingExposure = held.exposure;
      invalidate();
    };
  }, [exposure, gl, invalidate, toneMapping]);
  return null;
}

export function WorldCanvasFaultNotice({ fault, locale }: { readonly fault: WorldCanvasFault; readonly locale: string }) {
  return (
    <div role="alert" data-slot="world-canvas-fault" data-fault={fault} className="pointer-events-none absolute inset-0 z-40 flex items-center justify-center bg-background/90 p-4 text-center text-sm text-foreground">
      <p className="max-w-md">{worldCanvasMessage(fault, locale)}</p>
    </div>
  );
}
