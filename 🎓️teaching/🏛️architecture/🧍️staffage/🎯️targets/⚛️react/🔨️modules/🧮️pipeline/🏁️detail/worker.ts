import { unpackAsset } from "../../📚️catalog/🗜️payload/🟦️.ts";
import { axonometricCamera } from "../../../../../🔨️modules/🎨️depiction/🔭️views/🟦️.ts";
import { mmPerMetre } from "../../../../../🔨️modules/📐️units/🟦️.ts";
import { flowFrameOf } from "../../🌊️flow/🟦️.ts";
import { evaluateState, framingSceneOf, inlineSvg, sceneOf, structureOf, thermalOf } from "../🟦️.ts";
import { framingQueries } from "../🎥️framing/🟦️.ts";
import { ensureViewpoint } from "../🦥️lazy/🟦️.ts";
import type { DetailMessage, DetailReply, DetailSample } from "./🟦️.ts";

let ownAsset: ReturnType<typeof unpackAsset> | undefined;
const windows = new Map<string, DetailSample[]>();
let delivered: string | undefined;
const send = (reply: DetailReply): void => globalThis.postMessage(reply);
globalThis.onmessage = async ({ data }: MessageEvent<DetailMessage>) => {
  try {
    const asset = ownAsset ?? data.asset ?? (data.packed === undefined ? undefined : unpackAsset(data.packed));
    ownAsset = asset;
    if (asset === undefined) throw new Error("Detail worker has no asset");
    const { input } = data;
    await ensureViewpoint(input.activeOptions.viewpoint);
    const queries = input.query.kind === "clip" ? framingQueries(asset, input.query) : [input.query];
    const total = queries.length * 2 + 1;
    let done = 0;
    const samples = async (options: typeof input.activeOptions, flowing: boolean): Promise<DetailSample[]> => {
      const key = input.query.kind === "clip" ? JSON.stringify([input.query.clip, input.query.space, options, input.styling?.style.id, flowing]) : "";
      const known = key === "" ? undefined : windows.get(key);
      if (known !== undefined) { done += queries.length; send({ kind: "progress", done, total }); return known; }
      const result: DetailSample[] = [];
      for (const query of queries) {
        const state = evaluateState(asset, query, options.representation, input.styling);
        const scene = input.query.kind === "clip" ? framingSceneOf(state, options) : sceneOf(state, options);
        const textScene = { ...scene, layers: scene.layers.map(layer => ({ ...layer, items: layer.items.filter(item => item.kind === "text") })) };
        const flow = flowing ? flowFrameOf(state, options.viewpoint, mmPerMetre(options.scale), options.viewpoint === "axonometric" ? axonometricCamera(options.axonometric) : undefined) : undefined;
        result.push({ scene: textScene, ...(flow === undefined ? {} : { flow }) });
        send({ kind: "progress", done: ++done, total });
        await new Promise<void>(resolve => setTimeout(resolve, 0));
      }
      if (key !== "") { windows.set(key, result); if (windows.size > 16) windows.delete(windows.keys().next().value!); }
      return result;
    };
    const anchorSamples = await samples(input.anchorOptions, false);
    const activeSamples = await samples(input.activeOptions, input.flowing);
    const state = evaluateState(asset, input.query, input.figureOptions.representation, input.styling);
    const scene = sceneOf(state, input.figureOptions);
    const markup = inlineSvg(scene);
    const thermal = thermalOf(state, input.figureOptions.environment);
    const structure = structureOf(state);
    send({ kind: "progress", done: ++done, total });
    const key = input.query.kind === "clip" ? JSON.stringify([input.query.clip, input.query.space, input.anchorOptions, input.activeOptions, input.styling?.style.id, input.flowing]) : undefined;
    const framing = key !== undefined && key === delivered ? {} : { anchorSamples, activeSamples };
    send({ kind: "result", payload: { query: input.query, ...framing, scene, markup, loads: state.loads, thermal, structure } });
    delivered = key;
  } catch (error) { send({ kind: "error", error: error instanceof Error ? error.message : String(error) }); }
};
