/** 🏷️ The file names of the 3D model set of an asset in a style, the one name rule of the library, the batch, the command line and the React downloads. A style other than realistic is the last word before the extension (`<asset>.<pose>.<style>.glb`, `<asset>.<clip>.s<scale>.<view>.<style>.fbx`, `<asset>.<id>.<kind>.<style>.json`, `<asset>.<style>.zip`), so the files of two styles never overwrite each other; the realistic files keep the names below. `<asset>.<pose>.glb` (every authored scale and mode as glTF scenes), `<asset>.<pose>.pose.json` and `<asset>.<clip>.clip.json` (the multi-scene model of a pose and of a clip; a pose and a clip of one asset may share an id, so the file says which it holds), `<asset>.<clip>.s<scale>.<view>.fbx` (one clip at one scale in one view, one scene per file) and `<asset>.zip`.
 *
 * Kept free of every other import: a page that only names a download (the archive entry) must not load the model pipeline.
 *
 * @see ../🟦️.ts — `plannedFiles`, the whole file set
 */
import type { Slug, StyleId } from "../../../../🧬️schema/🟦️.ts";
import type { View } from "../../../🔗️contracts/🟦️.ts";

const tag = (style: StyleId): string => (style === "realistic" ? "" : `.${style}`);

/** 🏷️ The file name of the GLB of a pose in a style: `<asset>.<pose>[.<style>].glb`. */
export const glbName = (asset: Slug, pose: Slug, style: StyleId): string => `${asset}.${pose}${tag(style)}.glb`;

/** 🎞️ The GLB of a clip, distinguished from a pose with the same id. */
export const glbClipName = (asset: Slug, clip: Slug, style: StyleId): string => `${asset}.${clip}.clip${tag(style)}.glb`;

/** 🏷️ The file name of the model JSON of a pose (`<asset>.<pose>.pose[.<style>].json`) or a clip (`<asset>.<clip>.clip[.<style>].json`) in a style. */
export const modelName = (asset: Slug, kind: "pose" | "clip", id: Slug, style: StyleId): string => `${asset}.${id}.${kind}${tag(style)}.json`;

/** 🏷️ The file name of the FBX of a clip at a scale in a view in a style: `<asset>.<clip>.s<scale>.<view>[.<style>].fbx`. */
export const fbxName = (asset: Slug, clip: Slug, scale: number, view: View, style: StyleId): string => `${asset}.${clip}.s${scale}.${view}${tag(style)}.fbx`;

/** 🏷️ The file name of the ZIP of an asset in a style: `<asset>[.<style>].zip`. */
export const zipName = (asset: Slug, style: StyleId): string => `${asset}${tag(style)}.zip`;
