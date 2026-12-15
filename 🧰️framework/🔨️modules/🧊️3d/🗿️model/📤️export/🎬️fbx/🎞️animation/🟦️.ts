/** 🎞️ FBX animation curves from model tracks: per-axis curves at exactly the keys of the track, continuous unwrapped Euler rotation, and, for a document whose rotation keys lie further apart than the reduction allows (`MAX_KEY_ARC_RAD`), extra keys on the quaternion arc so that linear Euler interpolation follows it.
 *
 * @see https://help.autodesk.com/view/FBX/2017/ENU/?guid=__cpp_ref_class_fbx_anim_curve_html
 */
import type { Animation, Track, Vec3 } from "../../../🧬️schema/🟦️.ts";
import { MAX_KEY_ARC_RAD, trackTimes } from "../../../🎞️keys/🟦️.ts";
import { qConj, qDot, qMul, qNormalize, qSlerp } from "../../../🧮️math/🟦️.ts";
import { eulerDegrees, unwrapDegrees } from "../📐️euler/🟦️.ts";
import { srgbEncode } from "../🎨️material/🟦️.ts";
import * as portable from "../../../🧮️math/🎯️portable/🟦️.ts";

/** 📈️ One curve per component: key times in seconds and values. */
export type Curves = { readonly times: readonly number[]; readonly components: readonly (readonly number[])[]; readonly step: boolean };

/** 📐️ Translation or scale track: three component curves. */
export function vectorCurves(animation: Pick<Animation, "times">, track: Track): Curves {
  const keys = track.keys.length;
  return { times: trackTimes(animation, track), components: [0, 1, 2].map((axis) => Array.from({ length: keys }, (_, key) => track.values[key * 3 + axis])), step: track.interpolation === "step" };
}

/** 🔄️ Rotation track as Euler degrees about the XYZ axes of `Lcl Rotation`; `preRotation` (a quaternion) is divided out, long arcs are subdivided and every key is unwrapped against the previous one. */
export function rotationCurves(animation: Pick<Animation, "times">, track: Track, preRotation: readonly number[] | undefined): Curves {
  const step = track.interpolation === "step";
  const times = trackTimes(animation, track);
  const inversePre = preRotation ? qConj(preRotation) : undefined;
  const keys: { t: number; q: number[] }[] = [];
  for (let key = 0; key < times.length; key++) {
    let q: number[] = [...qNormalize(track.values.slice(key * 4, key * 4 + 4))];
    if (inversePre) q = qMul(inversePre, q) as unknown as number[];
    if (keys.length > 0 && qDot(keys[keys.length - 1].q, q) < 0) q = q.map((value) => -value);
    if (!step && keys.length > 0) {
      const previous = keys[keys.length - 1];
      const angle = 2 * portable.acos(Math.min(1, Math.abs(qDot(previous.q, q))));
      const segments = Math.ceil(angle / MAX_KEY_ARC_RAD);
      for (let part = 1; part < segments; part++) keys.push({ t: previous.t + ((times[key] - previous.t) * part) / segments, q: qSlerp(previous.q, q, part / segments) as unknown as number[] });
    }
    keys.push({ t: times[key], q });
  }
  const out: number[] = [];
  const components: number[][] = [[], [], []];
  let previous: Vec3 | undefined;
  for (const { t, q } of keys) {
    const angles = unwrapDegrees(eulerDegrees(q), previous);
    previous = angles;
    out.push(t);
    angles.forEach((value, axis) => components[axis].push(value));
  }
  return { times: out, components, step };
}

/** 🎨️ Colour track (`baseColor` rgba or `emissive` rgb) as three sRGB-encoded component curves; reports whether alpha varies. */
export function colourCurves(animation: Pick<Animation, "times">, track: Track, stride: 3 | 4): Curves & { readonly alphaVaries: boolean } {
  const count = track.keys.length;
  const components = [0, 1, 2].map((axis) => Array.from({ length: count }, (_, key) => srgbEncode(track.values[key * stride + axis])));
  let alphaVaries = false;
  if (stride === 4) for (let key = 1; key < count; key++) if (track.values[key * 4 + 3] !== track.values[3]) alphaVaries = true;
  return { times: trackTimes(animation, track), components, alphaVaries, step: track.interpolation === "step" };
}
