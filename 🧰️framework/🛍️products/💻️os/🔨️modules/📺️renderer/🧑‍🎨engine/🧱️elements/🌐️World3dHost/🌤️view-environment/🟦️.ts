/** 🌤️ The view options of a world surface (`environmentJson`): lighting, exposure, tone mapping and shading, with the
 * canvas messages for a missing or lost graphics context. Without any option a surface keeps the host's own look.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | World3dHost}; pinned by `🧫️fixtures/🌤️view-environment.json`.
 */
import { localizedLabelTextV1 } from "../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
import { type WorldEnvironmentRecord, type WorldMeshData } from "../🔭️scene-schema/🟦️.ts";

export const WORLD_LIGHTINGS = ["studio", "outdoor", "neutral", "scene"] as const;
export const WORLD_TONE_MAPPINGS = ["none", "aces", "agx", "neutral"] as const;
export const WORLD_SHADINGS = ["material", "clay", "normals", "uv", "wireframe", "overlay"] as const;

export type WorldViewOptions = {
  readonly lighting?: (typeof WORLD_LIGHTINGS)[number];
  readonly exposure?: number;
  readonly toneMapping?: (typeof WORLD_TONE_MAPPINGS)[number];
  readonly shading?: (typeof WORLD_SHADINGS)[number];
};

const word = <T extends string>(words: readonly T[], value: unknown): T | undefined => (words.includes(value as T) ? (value as T) : undefined);

/** 🎛️ The options an environment names, `null` when it names none; unknown words and negative exposures count as absent. */
export function parseWorldViewOptions(environment: WorldEnvironmentRecord | null | undefined): WorldViewOptions | null {
  if (!environment) return null;
  const lighting = word(WORLD_LIGHTINGS, environment.lighting);
  const toneMapping = word(WORLD_TONE_MAPPINGS, environment.toneMapping);
  const shading = word(WORLD_SHADINGS, environment.shading);
  const exposure = typeof environment.exposure === "number" && Number.isFinite(environment.exposure) && environment.exposure >= 0 ? environment.exposure : undefined;
  if (lighting === undefined && toneMapping === undefined && shading === undefined && exposure === undefined) return null;
  return { ...(lighting && { lighting }), ...(exposure !== undefined && { exposure }), ...(toneMapping && { toneMapping }), ...(shading && { shading }) };
}

/** 🪟️ Whether the default edge outline is drawn: the selection lane decides; absent, a surface with view options or a
 * typed (large) body draws none, so no outline is ever computed for geometry that does not ask for it. */
export function worldDefaultEdgesShown(showEdges: boolean | undefined, data: WorldMeshData | undefined, options: WorldViewOptions | null): boolean {
  return showEdges ?? !(options !== null || data?.positions instanceof Float32Array);
}

/** 🛟️ Why the canvas cannot draw. */
export type WorldCanvasFault = "unavailable" | "lost";

const CANVAS_MESSAGES: Readonly<Record<WorldCanvasFault, Readonly<Record<"en" | "de", string>>>> = {
  unavailable: {
    en: "3D view unavailable: this browser or device provides no WebGL 2. Turn on hardware acceleration or use another browser.",
    de: "3D-Ansicht nicht verfügbar: Dieser Browser oder dieses Gerät stellt kein WebGL 2 bereit. Schalte die Hardwarebeschleunigung ein oder verwende einen anderen Browser.",
  },
  lost: {
    en: "The graphics context was lost. The view returns as soon as the system restores it.",
    de: "Der Grafikkontext ging verloren. Die Ansicht kehrt zurück, sobald das System ihn wiederherstellt.",
  },
};

export function worldCanvasMessage(fault: WorldCanvasFault, locale: string): string {
  return localizedLabelTextV1(CANVAS_MESSAGES[fault], locale);
}

/** 🔎️ Whether this page can create a WebGL 2 context; a page without the interface at all (a test document) is not judged. */
export function worldWebglAvailable(probe: () => unknown = () => document.createElement("canvas").getContext("webgl2"), judged: boolean = typeof WebGL2RenderingContext !== "undefined"): boolean {
  if (!judged) return true;
  try {
    const context = probe() as { getExtension?: (name: string) => { loseContext?: () => void } | null } | null;
    context?.getExtension?.("WEBGL_lose_context")?.loseContext?.();
    return context !== null && context !== undefined;
  } catch {
    return false;
  }
}

/** 📡️ Follows one canvas's context: `lost` is prevented from being final, `restored` is reported; returns the unsubscribe. */
export function watchWorldContext(canvas: EventTarget, onChange: (lost: boolean, event: Event) => void): () => void {
  const lost = (event: Event) => {
    event.preventDefault();
    onChange(true, event);
  };
  const restored = (event: Event) => onChange(false, event);
  canvas.addEventListener("webglcontextlost", lost);
  canvas.addEventListener("webglcontextrestored", restored);
  return () => {
    canvas.removeEventListener("webglcontextlost", lost);
    canvas.removeEventListener("webglcontextrestored", restored);
  };
}
