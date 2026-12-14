/** 🧳️ `pull-walk` of the traveller: the walk of the commuter's family (the pelvis keyed at its highest at heel-off, where the stance leg cannot reach, so the pelvis left its path within 25 ms after either heel-off), with the trolley keyed to that pelvis path. The legs are keyed anew on the family's numbers at this person's size (stride 1.224 m in 1.2 s, pelvis 16 to 59 mm under standing height, foot flat from 0.125 to 0.4 s, toe-off at 0.75 s); the pulling arm keeps its keys: it is almost straight and in line with the case, so the case can only follow the hand. At every key the case is put back under the hand, its wheels on the ground (lift) and its handle in the hand (slide and tilt), where the old keys let the handle wander up to 9 mm off the hand within a cycle. The text said 1.2 m/s for 1.22 m in 1.2 s: it is 1.0 m/s.
 * @see ../stride.ts — the walk */
import type { Bench } from "../lab.ts";
import { settle, walk } from "../stride.ts";

export default (bench: Bench): void => {
  const { clip, anchor } = bench;
  const size = 1.02;
  walk(
    bench,
    {
      stride: { durationS: 1.2, strideM: 1.224, leadM: 0.204, flatS: 0.125, riseS: 0.4, toeOffS: 0.75, strikeDeg: 12, pushDeg: 55, clearanceM: 0.0306, toeHoldS: 0.25 },
      ballOnS: 0.15,
      heelOffS: 0.375,
      stepS: 0.025,
      pelvis: { meanM: -0.037 * size, bobM: 0.021 * size, highS: 0.36, swayM: 0.012 * size, fastS: 0.075 },
      pose: "contact-left",
      moved: { "0.144": 0.15, "0.372": 0.375, "0.744": 0.75, "0.972": 0.975 },
    },
    (_, offsets, root) => {
      const gap = (): [number, number] => [anchor(offsets, "case-handle").x - anchor(offsets, "grip-l").x, anchor(offsets, "case-handle").y - anchor(offsets, "grip-l").y];
      settle(offsets, [["case-lift", "dx"], ["case-slide", "dx"], ["suitcase", "angleDeg"]], () => [anchor(offsets, "case-wheel-patch", root).y, ...gap()]);
    },
  );
  for (const [language, from, to] of [["en", "at 1.2 m/s", "at 1.0 m/s (3.7 km/h)"], ["de", "mit 1,2 m/s", "mit 1,0 m/s (3,7 km/h)"]] as const) {
    if (!clip.description[language].includes(from)) throw new Error(`the ${language} text has no "${from}"`);
    clip.description[language] = clip.description[language].replace(from, to);
  }
};
