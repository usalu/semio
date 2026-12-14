/** 📦️ `push-walk` of the courier: heel and ball of a foot were in contact together while the foot was not flat, and the pelvis, which the ground places by the lowest contact, stepped up and down at the contact changes (0.12, 0.168, 0.47, 0.5 s and half a cycle later) by more than the weight of courier and truck allows: the feet would have had to pull. The legs are keyed anew (stride 1.14 m in 1.2 s, 0.95 m/s, pelvis 16 to 59 mm under standing height, foot flat from 0.125 to 0.4 s, toe-off at 0.75 s, a key every 0.0125 s); at every key the two sliding joints of the truck take the pelvis path out, so it rolls on the ground at the steady speed of the walk with the tilt it had, and both arms reach so that the hands are on the bow handle as they were. Trunk, neck and head keep their keys.
 * @see ../stride.ts — the walk */
import type { Bench } from "../lab.ts";
import { steady, walk } from "../stride.ts";

export default (bench: Bench): void => {
  const size = 1.02;
  walk(
    bench,
    {
      stride: { durationS: 1.2, strideM: 1.14, leadM: 0.19, flatS: 0.125, riseS: 0.4, toeOffS: 0.75, strikeDeg: 12, pushDeg: 55, clearanceM: 0.0306, toeHoldS: 0.25 },
      ballOnS: 0.15,
      heelOffS: 0.375,
      stepS: 0.0125,
      pelvis: { meanM: -0.037 * size, bobM: 0.021 * size, highS: 0.36, swayM: 0.006, fastS: 0.075 },
      pose: "walking-contact",
      moved: { "0.12": 0.15, "0.168": 0.15, "0.408": 0.375, "0.72": 0.75, "0.768": 0.75, "1.008": 0.975 },
    },
    steady(bench, 1.14 / 1.2, { wheel: "wheel-contact-l", lift: ["truck-lift", "dx"], reach: ["truck-reach", "dy"], handle: "handle-grip", grip: "grip-r", arm: ["arm-r", "forearm-r"], both: ["arm-l", "forearm-l"] }),
  );
};
