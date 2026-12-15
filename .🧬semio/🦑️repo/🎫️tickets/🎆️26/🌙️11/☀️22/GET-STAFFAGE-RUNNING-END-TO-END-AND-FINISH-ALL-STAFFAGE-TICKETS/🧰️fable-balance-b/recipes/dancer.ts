/** 🩰️ `plies-and-rises` of the dancer: the root stood still while the feet had to stay where they were, so the knees were keyed bent in first position and on demi-pointe (23° and 21°), and snapped straight and back within 0.13 s around the lift of the heels at 2.2 s and their return at 3.8 s. The root now follows the planted balls of the feet (`plant`), so the legs are what the exercise asks for: straight in first position, a demi-plié with the heels down that is deepest at 1 s (the leg pose of the old key of 1 s), straight again at 2 s, the rise onto demi-pointe with straight knees to 3 s (the leg pose of `releve-first`) and the lowering to 4 s, each on `sin²` so every turn of direction is at rest; the pelvis travels 8 cm forward over the balls in the rise. Arms, trunk and head keep their path; one key every 1/12 s.
 * @see ../lab.ts — the bench */
import type { Bench } from "../lab.ts";

const LEG = ["thigh", "shank", "foot", "toe"] as const;
const CHANNELS = ["angleDeg", "abductionDeg", "twistDeg"] as const;

export default ({ asset, clip, before, was, key, anchor }: Bench): void => {
  const pose = (id: string) => asset.poses.find((p: any) => p.id === id).bones;
  const deepest = before.keys.find((k: any) => k.t === 1).bones;
  const leg = (source: any, bone: string) => Object.fromEntries(CHANNELS.map((c) => [c, source[bone]?.[c] ?? 0])) as Record<(typeof CHANNELS)[number], number>;
  const straight = pose("first-position");
  const plie = { ...straight, ...deepest };
  const risen = pose("releve-first");
  const keys = [];
  for (let i = 0; i <= 48; i++) {
    const t = i / 12;
    const offsets = structuredClone(was(t));
    const [target, weight] = t <= 2 ? [plie, Math.sin((Math.PI * t) / 2) ** 2] : [risen, Math.sin((Math.PI * (t - 2)) / 2) ** 2];
    for (const side of ["l", "r"]) {
      for (const part of LEG) {
        const bone = `${part}-${side}`;
        const [a, b] = [leg(straight, bone), leg(target, bone)];
        offsets[bone] = { angleDeg: a.angleDeg + (b.angleDeg - a.angleDeg) * weight, abductionDeg: a.abductionDeg + (b.abductionDeg - a.abductionDeg) * weight, twistDeg: a.twistDeg + (b.twistDeg - a.twistDeg) * weight, dx: 0, dy: 0 };
      }
      if (t > 0 && t <= 2) {
        const tilt = (deg: number): number => {
          offsets[`foot-${side}`]!.angleDeg = deg;
          return anchor(offsets, `heel-${side}`).y - anchor(offsets, `contact-${side}`).y;
        };
        let [x0, x1] = [offsets[`foot-${side}`]!.angleDeg, offsets[`foot-${side}`]!.angleDeg + 1];
        let [f0, f1] = [tilt(x0), tilt(x1)];
        for (let n = 0; n < 30 && Math.abs(f1) > 1e-10; n++) {
          const x2 = x1 - (f1 * (x1 - x0)) / (f1 - f0);
          [x0, f0, x1] = [x1, f1, x2];
          f1 = tilt(x1);
        }
      }
    }
    keys.push(key(t, t >= 3 && t < 4 ? "releve-first" : "first-position", offsets));
  }
  clip.keys = keys;
  clip.rootMotion = "plant";
  clip.advanceM = 0;
  clip.contacts = [
    { anchor: "contact-l", fromS: 0, toS: 4 },
    { anchor: "contact-r", fromS: 0, toS: 4 },
    { anchor: "heel-l", fromS: 0, toS: 2 },
    { anchor: "heel-r", fromS: 0, toS: 2 },
  ];
};
