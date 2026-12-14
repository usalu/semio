/** 🔬️ Re-plays a model's clips and compares every raw sample (bone, glyph, colour) with the document's tracks, so the proof needs nothing but the `onSample` option of the model.
 *
 * @see ../../../🔨️modules/🧊️volume/🟦️.ts — `SharedModelOptions.onSample`
 */
import { evaluateKeys, kindOf, rotationAngle, silentOperation, type ModelDocument, type Operation, type Track } from "../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import { modelOf, type ModelOptions } from "../../../🔨️modules/🧊️volume/🟦️.ts";
import type { Asset } from "../../../🧬️schema/🟦️.ts";

/** 🔬️ One raw sample: clip id, time in seconds, target of its track and value. */
export type SampleRecord = readonly [clip: string, timeS: number, target: Track["target"], value: readonly number[]];

/** 🔬️ What {@link checkSamples} measured: samples compared, tracks of the document and the worst difference per kind (metres or unitless for translation, scale and colour; radians for rotation); `records` holds every raw sample when asked to keep them. */
export type SampleCheck = { readonly records: readonly SampleRecord[]; readonly samples: number; readonly tracks: number; readonly worst: { readonly translation: number; readonly rotation: number; readonly scale: number; readonly colour: number } };

/** 🔬️ Builds the document of `options`, builds it a second time with `onSample` set and compares each sample with the first document's tracks evaluated at the sample time, or with the rest value of its node or material where the document has no track. */
export async function checkSamples(asset: Asset, options: ModelOptions, operation: Operation = silentOperation, keep = false): Promise<SampleCheck & { readonly document: ModelDocument }> {
  const document = await modelOf(asset, options, operation);
  const nodes = new Map(document.nodes.map((n) => [n.id, n]));
  const materials = new Map(document.materials.map((m) => [m.id, m]));
  const keyed = new Map(document.animations.map((animation) => [animation.id, new Map(animation.tracks.map((t) => [JSON.stringify(t.target), { times: t.keys.map((k) => animation.times[k]!), values: t.values, options: { ...kindOf(t), interpolation: t.interpolation } }] as const))] as const));
  const worst = { translation: 0, rotation: 0, scale: 0, colour: 0 };
  const records: SampleRecord[] = [];
  let samples = 0;
  await modelOf(asset, { ...options, onSample: (clip, timeS, target, value) => {
    const track = keyed.get(clip)!.get(JSON.stringify(target));
    const got = track !== undefined ? evaluateKeys(track.times, track.values, track.options, timeS) : "node" in target ? nodes.get(target.node)![target.path] : materials.get(target.material)!.baseColor;
    const kind = "material" in target ? "colour" : target.path;
    const error = kind === "rotation" ? rotationAngle(got, value) : Math.max(...value.map((v, i) => Math.abs(v - got[i]!)));
    samples += 1;
    if (keep) records.push([clip, timeS, target, value]);
    if (error > worst[kind]) worst[kind] = error;
  } }, operation);
  return { document, records, samples, tracks: document.animations.reduce((n, a) => n + a.tracks.length, 0), worst };
}
