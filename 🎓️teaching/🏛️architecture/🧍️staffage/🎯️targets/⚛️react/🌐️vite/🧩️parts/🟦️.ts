/** 🧩️ Describes and packs independent authored volume parts. */
import { deflateSync } from "node:zlib";
import type { StaffageAssetPayload } from "../🟦️.ts";
import type { VolumePart } from "../../🔨️modules/📚️catalog/🧩️parts/🟦️.ts";

/** 🗂️ The scales and statuses carried by an asset index without their geometry. */
export type VolumeIndex = { readonly revision: string; readonly volumes: readonly { readonly denominator: number; readonly status: "authored" | "unavailable" }[] };

/** 🗂️ Reads only each scale's lightweight identity from the indexed payload. */
export function volumeIndexOf(payload: StaffageAssetPayload): VolumeIndex {
  const ranges = payload.volumeIndex?.ranges ?? {};
  const volumes = Object.entries(ranges).map(([scale, [start, end]]) => {
    const volume = JSON.parse(payload.json.slice(start, end)) as { readonly status: "authored" | "unavailable"; readonly denominator: number };
    if (volume.denominator !== Number(scale) || (volume.status !== "authored" && volume.status !== "unavailable")) throw new Error("Invalid authored volume index");
    return { denominator: volume.denominator, status: volume.status };
  }).sort((a, b) => a.denominator - b.denominator);
  return { revision: payload.revision, volumes };
}

/** 📦️ Compresses exactly one authored volume under the source asset revision. */
export function volumePartOf(payload: StaffageAssetPayload, denominator: number): VolumePart {
  const range = payload.volumeIndex?.ranges[String(denominator)];
  if (range === undefined) throw new RangeError(`No volume at 1:${denominator}`);
  const [start, end] = range;
  return { revision: payload.revision, denominator, codec: "deflate-base64", data: deflateSync(payload.json.slice(start, end), { level: 3 }).toString("base64") };
}

/** 🗜️ The header and drawings shipped independently of volume geometry. */
export type VolumeHead = { readonly header: string; readonly drawings: Readonly<Record<string, string>>; readonly index: VolumeIndex };
const compact = (value: unknown): string => {
  const negativeZero = (JSON as JSON & { rawJSON(value: string): unknown }).rawJSON("-0");
  return JSON.stringify(value, (_key, field) => Object.is(field, -0) ? negativeZero : field);
};
const pack = (text: string): string => deflateSync(text, { level: 3 }).toString("base64");

/** 🧾️ Packs the asset's header and drawings without its separately transferred volumes. */
export function volumeHeadOf(payload: StaffageAssetPayload): VolumeHead {
  const header = JSON.parse(payload.volumeIndex === undefined ? payload.json : payload.json.slice(0, payload.volumeIndex.headerEnd) + "}");
  const drawings: Record<string, string> = {};
  for (const [scale, representation] of Object.entries(header.representations ?? {})) {
    if (representation && typeof representation === "object" && "geometry" in representation) {
      drawings[scale] = pack(compact(representation.geometry));
      delete representation.geometry;
    }
  }
  return { header: pack(compact(header)), drawings, index: volumeIndexOf(payload) };
}
