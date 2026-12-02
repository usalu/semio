/** 🧊️ The site's door to the 3D stage: the interface the stage component drives and the loader that fetches the renderer and the figures lazily, so the home page and the catalog pages never download WebGL code or staffage assets.
 *
 * Loading is the expensive part and reports progress and honours an `AbortSignal`: the renderer chunk, the compiled player document, its tessellation and the bake of every clip. Rendering is capped at a pixel ratio of 2, sleeps while the canvas is off screen or the page is hidden and falls back to the software rasteriser when WebGL is missing.
 * The renderer owns its loop, pointer, wheel and keyboard orbit; this door only feeds it the latest snapshot and the camera rig.
 *
 * @see ../../../../../../🔨️modules/🧊️scene3d/🟦️.ts — the renderer
 * @see ../../../../../../🔨️modules/🧍️figures/🟦️.ts — the figure baker
 * @see ../../../../../../../🏛️architecture/🧍️staffage/🗂️catalog/👤️humans — the player assets
 */
import type { Discipline, NetHeight } from "../🟦️.ts";
import type { RigKind, Snapshot } from "../🎞️timeline/🟦️.ts";

/** ⏳️ Progress and cancellation of a long operation. */
export type Control = { readonly signal?: AbortSignal; readonly onProgress?: (fraction: number, label: string) => void };

/** 👁️ What the reader can change about the look of the 3D view without reloading it: the surroundings, a bolder high-contrast picture and the ball trail. */
export type StageLook = { readonly environment?: boolean; readonly highContrast?: boolean; readonly trail?: boolean };

/** 🧊️ A running 3D stage on one canvas. */
export interface Stage3D {
  readonly setLook: (look: StageLook) => void;
  readonly setRig: (rig: RigKind) => void;
  readonly setSnapshot: (snapshot: Snapshot) => void;
  readonly resize: (width: number, height: number) => void;
  readonly dispose: () => void;
}

/** ⚙️ What the stage is created with. */
export type Stage3DOptions = { readonly discipline: Discipline; readonly net: NetHeight; readonly reducedMotion: boolean; readonly rig: RigKind; readonly look: StageLook } & Control;

type Renderer = typeof import("../../../../../../🔨️modules/🧊️scene3d/🟦️.ts");
type Figures = typeof import("../../../../../../🔨️modules/🧍️figures/🟦️.ts");
type CompiledPlayer = Parameters<Figures["loadCompiledFigure"]>[0];
type PlayerAsset = Parameters<Figures["loadFigure"]>[0]["asset"];

const renderers = import.meta.glob<Renderer>("../../../../../../🔨️modules/🧊️scene3d/🟦️.ts");
const figures = import.meta.glob<Figures>("../../../../../../🔨️modules/🧍️figures/🟦️.ts");
const indoorPlayer = import.meta.glob<CompiledPlayer>("../../../../../../../🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/volleyball-player/🔣️.json", { query: "?volleyball-player", import: "default" });
const beachPlayer = import.meta.glob<CompiledPlayer>("../../../../../../../🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/beach-volleyball-player/🔣️.json", { query: "?volleyball-player", import: "default" });

const props = import.meta.glob<{ readonly default: { readonly asset: PlayerAsset } }>("../../../../../../../🏛️architecture/🧍️staffage/🗂️catalog/🪑️objects/{volleyball-court,beach-volleyball-court,volleyball-net-system,volleyball,beach-volleyball}/🔣️.json");

const playerOf = (discipline: Discipline): (() => Promise<CompiledPlayer>) | undefined => Object.values(discipline === "beach" ? beachPlayer : indoorPlayer)[0];

/** ❓️ Whether this build has the renderer, the baker, the player asset of `discipline` and the court, net and ball assets; without them the site shows the 2D board. */
export const stage3dAvailable = (discipline: Discipline): boolean => Object.keys(renderers).length > 0 && Object.keys(figures).length > 0 && playerOf(discipline) !== undefined && Object.keys(props).length === 5;

const aborted = (signal: AbortSignal | undefined): void => {
  if (signal?.aborted) throw signal.reason ?? new DOMException("aborted", "AbortError");
};

/** 🧊️ Loads the renderer and the figures and creates a stage on `canvas`; rejects when a part is missing, WebGL and the software rasteriser are both unavailable, or `signal` aborts. */
export async function createStage3D(canvas: HTMLCanvasElement, options: Stage3DOptions): Promise<Stage3D> {
  const loadRenderer = Object.values(renderers)[0];
  const loadFigures = Object.values(figures)[0];
  const loadPlayer = playerOf(options.discipline);
  if (loadRenderer === undefined || loadFigures === undefined || loadPlayer === undefined) throw new Error("3D stage unavailable");
  options.onProgress?.(0, "renderer");
  const [renderer, baker, player] = await Promise.all([loadRenderer(), loadFigures(), loadPlayer()]);
  aborted(options.signal);
  const control: Control = { ...(options.signal === undefined ? {} : { signal: options.signal }), onProgress: (fraction, label) => options.onProgress?.(0.05 + fraction * 0.95, label) };
  const model = await baker.loadCompiledFigure(player, { ...control, onProgress: (fraction, label) => control.onProgress?.(fraction * 0.8, label) });
  aborted(options.signal);
  const assets = new Map<string, PlayerAsset>();
  for (const [path, load] of Object.entries(props)) assets.set(/\/([^/]+)\/🔣️\.json$/u.exec(path)![1]!, (await load()).default.asset);
  const sources = renderer.propSources(assets);
  const prop = (source: Parameters<Figures["loadFigure"]>[0], from: number): Promise<Awaited<ReturnType<Figures["loadFigure"]>>> => baker.loadFigure(source, { ...control, onProgress: (fraction, label) => control.onProgress?.(0.8 + (from + fraction) * 0.04, label) });
  const [indoorCourt, beachCourt, net, indoorBall, beachBall] = await Promise.all([prop(sources.court.indoor, 0), prop(sources.court.beach, 1), prop(sources.net, 2), prop(sources.ball.indoor, 3), prop(sources.ball.beach, 4)]);
  aborted(options.signal);
  let latest: Snapshot | null = null;
  const scene = renderer.createScene3d({ canvas, net: options.net, look: options.look, figures: { [options.discipline]: model }, props: { court: { indoor: indoorCourt, beach: beachCourt }, net, ball: { indoor: indoorBall, beach: beachBall } }, rig: options.rig, reducedMotion: options.reducedMotion, maxPixelRatio: 2 });
  return {
    setLook: (look) => Object.assign(scene.renderer.look, look),
    setRig: (rig) => scene.setRig(rig),
    setSnapshot: (snapshot) => {
      const first = latest === null;
      latest = snapshot;
      if (first) scene.start(() => latest!);
    },
    resize: (width, height) => scene.resize(width, height),
    dispose: () => scene.dispose(),
  };
}
