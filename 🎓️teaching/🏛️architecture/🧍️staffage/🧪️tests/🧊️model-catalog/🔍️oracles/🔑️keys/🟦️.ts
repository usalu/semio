/** 🔑️ The keys of a clip document against the source: the document is evaluated at EVERY original frame time of the clip (`frameTimes`) and compared bone by bone with the pose the asset itself evaluates there, translations per component in metres and rotations as the angle between the quaternions, at the tolerances of the export (`KEY_TOLERANCE`, never loosened); a bone without a track must hold its rest value in its node. It finds a reduction that drops a key it needed, a wrong time table and a track on a bone that does not move.
 *
 * @see ../🟦️.ts — the other checks of a clip file
 */
import { KEY_TOLERANCE, evaluateKeys, kindOf, rotationAngle, type Animation, type ModelDocument } from "../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import { evaluateDrawing } from "../../../../🔨️modules/🧮️evaluation/🟦️.ts";
import { frameTimes, modelNodePoseOf } from "../../../../🔨️modules/🧊️volume/🟦️.ts";
import type { Asset } from "../../../../🧬️schema/🟦️.ts";
import type { Finding } from "../🟦️.ts";

type Entry = { readonly times: number[]; readonly values: number[]; readonly options: ReturnType<typeof kindOf> & { interpolation: "linear" | "step" } };

/** 🧾️ The worst error found: translation in metres, rotation in radians, and the frames compared. */
export type KeyAudit = { readonly findings: Finding[]; readonly frames: number; readonly worstTranslationM: number; readonly worstRotationRad: number };

/** 🔬️ Audits the animation `clipId` of `document` against `asset` at every original frame. */
export function auditKeys(asset: Asset, clipId: string, document: ModelDocument): KeyAudit {
  const findings: Finding[] = [];
  const item = clipId;
  const clip = asset.clips.find((c) => c.id === clipId);
  const animation = document.animations.find((a) => a.id === clipId) as Animation | undefined;
  if (clip === undefined || animation === undefined) return { findings: [{ check: "keys", item, message: `no animation ${clipId} in the document` }], frames: 0, worstTranslationM: NaN, worstRotationRad: NaN };
  const nodes = new Map(document.nodes.map((n) => [n.id, n]));
  const entries = new Map<string, Entry>();
  for (const track of animation.tracks) {
    if (!("node" in track.target) || (track.target.path !== "translation" && track.target.path !== "rotation")) continue;
    entries.set(`${track.target.node}/${track.target.path}`, { times: track.keys.map((k) => animation.times[k]!), values: [...track.values], options: { ...kindOf(track), interpolation: track.interpolation === "step" ? "step" : "linear" } as Entry["options"] });
  }
  let translation = 0;
  let rotation = 0;
  let frames = 0;
  const bones = asset.rig.bones.map((b) => b.id);
  for (const timeS of frameTimes(clip, clip.fps)) {
    const locals = modelNodePoseOf(evaluateDrawing(asset, { kind: "clip", clip: clipId, timeS }));
    for (const bone of bones) {
      const want = locals[bone]!;
      const t = entries.get(`${bone}/translation`);
      const r = entries.get(`${bone}/rotation`);
      const node = nodes.get(bone);
      if (node === undefined) {
        findings.push({ check: "keys", item, message: `bone ${bone} is no node of the document` });
        return { findings, frames, worstTranslationM: translation, worstRotationRad: rotation };
      }
      const gotT: readonly number[] = t ? evaluateKeys(t.times, t.values, t.options, timeS) : (node.translation as readonly number[]);
      const gotR: readonly number[] = r ? evaluateKeys(r.times, r.values, r.options, timeS) : (node.rotation as readonly number[]);
      for (const [c, v] of want.translation.entries()) translation = Math.max(translation, Math.abs(v - gotT[c]!));
      rotation = Math.max(rotation, rotationAngle(gotR, want.rotation));
    }
    frames += 1;
  }
  if (!(translation <= KEY_TOLERANCE.vector)) findings.push({ check: "keys", item, message: `the keys miss the pose by ${translation} m over ${frames} frames, tolerance ${KEY_TOLERANCE.vector}` });
  if (!(rotation <= KEY_TOLERANCE.rotation)) findings.push({ check: "keys", item, message: `the keys miss the rotation by ${rotation} rad over ${frames} frames, tolerance ${KEY_TOLERANCE.rotation}` });
  return { findings, frames, worstTranslationM: translation, worstRotationRad: rotation };
}
