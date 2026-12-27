/** 📤️ The 3D downloads of the archive, behind one lazy door: GLB for a pose or clip (every authored scale and mode), FBX for a clip at one scale and representation, neutral model JSON and model ZIP. An animated file can select its interval and sampling rate; thermal scenes carry developed flow geometry at its first instant.
 *
 * @see ../🚪️gate/🟦️.tsx — how it is loaded
 * @see ../../📤️downloads/🟦️.ts — the export engine that calls it
 * @see ../../../../../🔨️modules/📤️export/🧊️glb/🟦️.ts — the library writers
 */
import { ModelRequestError, authoredScales, writeFbxDetailed, writeGlb, writeModel, writeModelBundle } from "@teaching/staffage";
import type { Asset, JobControl, ModelExportRange, SharedModelOptions, Slug, Text, View } from "@teaching/staffage";
import { spatialFilename, type SpatialExportFormat } from "../../📤️downloads/🟦️.ts";
import { analyticOptionsOf } from "../🏭️prepare/🟦️.ts";
import type { SpatialRequest } from "../🟦️.ts";
import type { ModelGeometryQuality } from "../../../../../🔨️modules/📤️export/🗿️model/🎚️quality/🟦️.ts";

/** ⚙️ What a 3D download is made of: analytic settings, representation, pose or clip, and optional animation interval. */
export type SpatialExportOptions = Pick<SpatialRequest, "style" | "styling" | "scale" | "view" | "environment" | "thermalQuantity" | "forceQuantity" | "range" | "theme"> & Pick<SharedModelOptions, "clipSpace"> & { readonly pose?: Slug; readonly clip?: Slug; readonly animation?: ModelExportRange; readonly geometryQuality?: ModelGeometryQuality };

/** 📦️ A finished 3D download. */
export type SpatialExport = { readonly bytes: Uint8Array; readonly filename: string; readonly mime: string; readonly notes: readonly Text[]; readonly representation: View | "all" };

/** 🏷️ The MIME type of each 3D format. */
export const SPATIAL_MIME: Readonly<Record<SpatialExportFormat, string>> = { glb: "model/gltf-binary", fbx: "application/octet-stream", model: "application/json", "model-zip": "application/zip" };

const encoder = new TextEncoder();

/** 🗒️ The notices of an encoder, one line per kind: the first message of each code with how many there were (an FBX of a rig of 60 meshes would otherwise repeat one remark 60 times). */
export function groupNotices(notices: readonly { readonly code: string; readonly message: Text }[]): readonly Text[] {
  const groups = new Map<string, { readonly message: Text; count: number }>();
  for (const notice of notices) {
    const found = groups.get(notice.code);
    if (found === undefined) groups.set(notice.code, { message: notice.message, count: 1 });
    else found.count += 1;
  }
  return [...groups.values()].map(({ message, count }) => (count === 1 ? message : { en: `${message.en} (${count} times)`, de: `${message.de} (${count} Mal)` }));
}

/** 🔎️ Why a 3D format cannot be made for an asset, or `null` when it can: no authored scale, no named pose for a GLB, no clip for an FBX. */
export function spatialRefusal(asset: Asset, format: SpatialExportFormat): ModelRequestError | null {
  if (authoredScales(asset.volumes).length === 0) return new ModelRequestError("model-no-authored-scale", asset.id);
  if (format === "fbx" && asset.clips.length === 0) return new ModelRequestError("model-no-clips", asset.id);
  if (format === "glb" && !asset.poses.some((pose) => pose.key !== true) && asset.clips.length === 0) return new ModelRequestError("model-unknown-pose", asset.id);
  return null;
}

/** 🚨️ Makes one 3D download. Throws {@link ModelRequestError} when the request names nothing the format can hold (a GLB without a pose, an FBX without a clip, a model without exactly one of them) and rejects with the signal's reason when cancelled. */
export async function exportSpatial(asset: Asset, format: SpatialExportFormat, options: SpatialExportOptions, control: JobControl = {}): Promise<SpatialExport> {
  const refusal = spatialRefusal(asset, format);
  if (refusal !== null) throw refusal;
  const analytic = analyticOptionsOf(options);
  const clipSpace = options.clipSpace ?? "world";
  const done = (bytes: Uint8Array, what: { readonly pose?: Slug; readonly clip?: Slug }, representation: View | "all", notes: readonly Text[] = []): SpatialExport => {
    const name = spatialFilename(asset, format, what, options.scale, options.view, options.style);
    const clip = asset.clips.find((candidate) => candidate.id === what.clip);
    const custom = options.animation !== undefined && clip !== undefined && (options.animation.startS !== 0 || options.animation.endS !== clip.durationS || options.animation.fps !== clip.fps);
    const tag = (custom ? `-t${String(options.animation!.startS).replace(".", "p")}-${String(options.animation!.endS).replace(".", "p")}-${options.animation!.fps}fps` : "") + (options.geometryQuality === "fine" && (format === "glb" || format === "fbx") ? "-fine" : "");
    return { bytes, filename: name.replace(/(\.[^.]+)$/u, `${tag}$1`), mime: SPATIAL_MIME[format], notes, representation };
  };
  if (format === "glb") {
    if (options.animation !== undefined && options.clip !== undefined) return done(await writeGlb(asset, { ...analytic, clipSpace, clip: options.clip, animation: options.animation, geometryQuality: options.geometryQuality }, control), { clip: options.clip }, "all");
    if (options.pose === undefined) throw new ModelRequestError("glb-needs-pose");
    return done(await writeGlb(asset, { ...analytic, pose: options.pose, geometryQuality: options.geometryQuality }, control), { pose: options.pose }, "all");
  }
  if (format === "fbx") {
    if (options.clip === undefined) throw new ModelRequestError("fbx-needs-clip");
    const result = await writeFbxDetailed(asset, { ...analytic, clipSpace, clip: options.clip, scale: options.scale, view: options.view, geometryQuality: options.geometryQuality, ...(options.animation === undefined ? {} : { animation: options.animation }) }, control);
    return done(result.bytes, { clip: options.clip }, options.view, groupNotices(result.notices));
  }
  if (format === "model") {
    if ((options.pose === undefined) === (options.clip === undefined)) throw new ModelRequestError("model-needs-one");
    const text = await writeModel(asset, { ...analytic, clipSpace, ...(options.pose === undefined ? { clip: options.clip! } : { pose: options.pose }) }, control);
    return done(encoder.encode(text), options.pose === undefined ? { clip: options.clip! } : { pose: options.pose }, "all");
  }
  return done(await writeModelBundle(asset, { ...analytic, clipSpace, scales: [options.scale], views: [options.view] }, control), {}, "all");
}
