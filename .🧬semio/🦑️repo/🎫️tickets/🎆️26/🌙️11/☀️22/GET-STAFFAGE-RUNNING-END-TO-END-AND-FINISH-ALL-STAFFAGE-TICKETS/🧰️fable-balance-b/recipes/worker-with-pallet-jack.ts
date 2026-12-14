/** 🏗️ `pull-walk` of the worker with the pallet jack: the courier's walk and its fault, heel and ball of a foot in contact together while the foot was not flat, so the pelvis stepped at the contact changes (0.12 and 0.72 s) and with it the 419 kg of truck and load that hang from it. The legs are keyed anew (stride 1.14 m in 1.2 s, 0.95 m/s, pelvis 16 to 59 mm under standing height at a steady speed along, foot flat from 0.125 to 0.4 s, toe-off at 0.75 s, a key every 0.0125 s); at every key the two sliding joints of the truck take the pelvis path out, so it rolls level at the steady speed of the walk, and the right arm reaches so that the hand is on the tiller grip as it was. Trunk, neck, head, tiller and the swinging left arm keep their keys.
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
      pelvis: { meanM: -0.037 * size, bobM: 0.021 * size, highS: 0.36, swayM: 0, fastS: 0.075 },
      pose: "pull-contact",
      moved: { "0.12": 0.15, "0.168": 0.15, "0.408": 0.375, "0.72": 0.75, "0.768": 0.75, "1.008": 0.975 },
    },
    steady(bench, 1.14 / 1.2, { wheel: "steer-contact", lift: ["jack-lift", "dx"], reach: ["jack-reach", "dy"], handle: "tiller-grip", grip: "grip-r", arm: ["arm-r", "forearm-r"] }),
  );
};
