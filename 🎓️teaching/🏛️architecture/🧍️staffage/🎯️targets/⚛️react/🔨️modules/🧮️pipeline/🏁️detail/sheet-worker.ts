import { ViewMissingError } from "@teaching/staffage";
import type { DepictionOptions, PlanarViewpoint } from "@teaching/staffage";
import { unpackAsset } from "../../📚️catalog/🗜️payload/🟦️.ts";
import { mmPerMetre } from "../../../../../🔨️modules/📐️units/🟦️.ts";
import { flowFrameOf } from "../../🌊️flow/🟦️.ts";
import { evaluateState, framingSceneOf, inlineSvg, sceneOf, structureOf, thermalOf } from "../🟦️.ts";
import { framingQueries } from "../🎥️framing/🟦️.ts";
import type { DetailSample } from "./🟦️.ts";
import type { SheetMessage, SheetRawCell, SheetReply } from "./sheet.ts";

let asset: ReturnType<typeof unpackAsset> | undefined;
const windows = new Map<string, DetailSample[]>();
const send = (reply: SheetReply): void => globalThis.postMessage(reply);
globalThis.onmessage = async ({ data }: MessageEvent<SheetMessage>) => {
  try {
    asset ??= data.asset ?? (data.packed === undefined ? undefined : unpackAsset(data.packed));
    if (asset === undefined) throw new Error("Sheet worker has no asset");
    const own = asset, { input } = data;
    const queries = input.query.kind === "clip" ? framingQueries(own, input.query) : [input.query];
    const views = ["elevation", "front", "plan"] as const;
    const total = views.filter(view => input.cells[view] !== null).length * (queries.length * 2 + 1);
    let done = 0;
    const samples = async (options: DepictionOptions, flowing: boolean): Promise<DetailSample[]> => {
      const key = input.query.kind === "clip" ? JSON.stringify([input.query.clip, input.query.space, options, input.styling?.style.id, flowing]) : "";
      const known = key ? windows.get(key) : undefined;
      if (known) { done += queries.length; send({ kind: "progress", done, total }); return known; }
      const result: DetailSample[] = [];
      for (const query of queries) {
        const state = evaluateState(own, query, options.representation, input.styling);
        const scene = input.query.kind === "clip" ? framingSceneOf(state, options) : sceneOf(state, options);
        const text = { ...scene, layers: scene.layers.map(layer => ({ ...layer, items: layer.items.filter(item => item.kind === "text") })) };
        const flow = flowing ? flowFrameOf(state, options.viewpoint, mmPerMetre(options.scale)) : undefined;
        result.push({ scene: text, ...(flow === undefined ? {} : { flow }) });
        send({ kind: "progress", done: ++done, total });
        await new Promise<void>(resolve => setTimeout(resolve, 0));
      }
      if (key) { windows.set(key, result); if (windows.size > 24) windows.delete(windows.keys().next().value!); }
      return result;
    };
    const cells = {} as Record<PlanarViewpoint, SheetRawCell>;
    for (const view of views) {
      const cell = input.cells[view];
      if (cell === null) { cells[view] = null; continue; }
      try {
        const anchorSamples = await samples(cell.anchorOptions, false);
        const activeSamples = await samples(cell.activeOptions, input.flowing);
        const state = evaluateState(own, input.query, cell.figureOptions.representation, input.styling);
        const scene = sceneOf(state, cell.figureOptions);
        cells[view] = { kind: "ready", anchorSamples, activeSamples, scene, markup: inlineSvg(scene) };
      } catch (error) { cells[view] = { kind: "failed", error: error instanceof Error ? error.message : String(error), missing: error instanceof ViewMissingError }; }
      send({ kind: "progress", done: ++done, total });
    }
    const first = views.map(view => input.cells[view]).find(cell => cell !== null);
    const state = evaluateState(own, input.query, first?.figureOptions.representation, input.styling);
    send({ kind: "result", payload: { query: input.query, cells, loads: state.loads, thermal: thermalOf(state, first?.figureOptions.environment), structure: structureOf(state) } });
  } catch (error) { send({ kind: "error", error: error instanceof Error ? error.message : String(error) }); }
};
