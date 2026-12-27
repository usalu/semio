/** 🧊️ A static pose or sampled clip as a GLB (binary glTF 2.0) holding every authored scale and mode: one glTF scene per scale and mode (`s50-body`, `s50-thermal`, `s50-structure`, `s100-body`, …) over one skeleton, each tessellated at the quality of its own scale and skinned to the rig, all seven views inside as `KHR_materials_variants` (the base materials carry the `light-solid` look a viewer shows without selecting a variant),
 * the feature edges as `lines` primitives under the line views the glyphs of the structural views as hidden-by-default solids of the structure scenes and the developed air flow of the pose (stream tubes with arrow heads, vapour and fog puffs, see ../../🧊️volume/🌊️flow) as hidden-by-default solids of the thermal scenes, shown by the `thermal` variant.
 *
 * A clip can select a bounded interval and sample rate. Bytes are deterministic.
 *
 * @see ../🗿️model/🟦️.ts — naming and options
 * @see ../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/📤️export/🧊️glb/🟦️.ts — `encodeGlb`
 */
import type { Asset, Slug } from "../../../🧬️schema/🟦️.ts";
import { encodeGlb, rangeAnimationAsync, validateModelExportRange, type ModelExportRange } from "../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import type { JobControl } from "../../🔗️contracts/🟦️.ts";
import { type AssetModelOptions, ModelRequestError, modelOfAsset } from "../../🧊️volume/🟦️.ts";
import { PHASES, cancellable, jobOf } from "../../🧊️volume/⏱️job/🟦️.ts";
import { resolvedOf, trianglesOf } from "../🗿️model/🟦️.ts";
import type { ModelGeometryQuality } from "../🗿️model/🎚️quality/🟦️.ts";
export type { ModelExportRange } from "../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";

/** ⚙️ One pose or a clip interval, with the authored scales selected by {@link AssetModelOptions}. */
export type GlbFileOptions = Omit<AssetModelOptions, "at" | "poses" | "clips"> & { readonly geometryQuality?: ModelGeometryQuality } & ({ readonly pose: Slug; readonly clip?: never; readonly animation?: never } | { readonly clip: Slug; readonly pose?: never; readonly animation: ModelExportRange });

/** 🔄️ A GLB with the number of triangles it holds (every triangle primitive of every scene, glyphs and air flow included; the seven variants share the geometry of their mode). */
export type GlbResult = { readonly bytes: Uint8Array; readonly triangles: number };

/** 🚨️ The GLB of one pose or clip interval and its triangle count; rejects invalid requests and cancellation. */
export async function writeGlbDetailed(asset: Asset, options: GlbFileOptions, control: JobControl = {}): Promise<GlbResult> {
  const clip = options.clip === undefined ? undefined : asset.clips.find((candidate) => candidate.id === options.clip);
  if (options.pose !== undefined && !asset.poses.some((p) => p.id === options.pose)) throw new ModelRequestError("model-unknown-pose", options.pose);
  if (options.clip !== undefined && clip === undefined) throw new ModelRequestError("model-unknown-clip", options.clip);
  const { pose, clip: clipId, animation, geometryQuality, ...rest } = options;
  if (animation !== undefined && clip !== undefined) { validateModelExportRange(animation, clip.durationS); if (Math.ceil(clip.durationS * animation.fps) + 1 > 36000) throw new ModelRequestError("model-bad-option", "clipFps"); }
  const job = jobOf(control, [{ label: PHASES.model, weight: 6 }, { label: PHASES.tessellate, weight: 3 }, { label: PHASES.edges, weight: 2 }, ...(animation === undefined ? [] : [{ label: PHASES.sample, weight: 1 }]), { label: PHASES.encode, weight: 1 }]);
  return cancellable(control, async () => {
    const procedural = await modelOfAsset(asset, animation === undefined ? { ...rest, at: { kind: "pose", pose: pose! }, poses: [pose!], clips: [] } : { ...rest, clipFps: animation.fps, at: { kind: "clip", clip: clipId!, timeS: animation.startS }, poses: [], clips: [clipId!] }, job.operation(0));
    const edged = await resolvedOf(asset, procedural, job, 1, { shareVertices: true, geometryQuality });
    const selected = animation === undefined ? edged : { ...edged, animations: await Promise.all(edged.animations.map((track) => track.id === clipId ? rangeAnimationAsync(track, animation, job.operation(3)) : track)) };
    const operation = job.operation(animation === undefined ? 3 : 4);
    const bytes = encodeGlb(selected, animation === undefined ? { pose: pose!, animations: false, variants: true, compact: true } : { animations: true, variants: true, compact: true }, operation);
    job.finish();
    return { bytes, triangles: trianglesOf(edged) };
  });
}

/** 🗂️ The GLB bytes of one pose or clip interval. */
export async function writeGlb(asset: Asset, options: GlbFileOptions, control: JobControl = {}): Promise<Uint8Array> {
  return (await writeGlbDetailed(asset, options, control)).bytes;
}
