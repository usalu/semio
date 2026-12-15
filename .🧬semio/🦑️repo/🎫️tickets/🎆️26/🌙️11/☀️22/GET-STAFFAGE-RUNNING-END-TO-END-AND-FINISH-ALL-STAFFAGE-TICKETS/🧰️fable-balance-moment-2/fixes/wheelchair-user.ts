/** 🦽️ Trial, not landed (see the report of the lane for what it reached and why it stays out of the catalog). The push stroke threw the trunk forward at a constant 96 degrees a second and stopped it within one key: up to 5 m/s² on 40 kg of trunk, head and arms, which puts the zero-moment point 0.12 m ahead of the castors and behind the rear axle in turn. The lean of the trunk is steered so that the point stays between the axles: the stroke starts and ends gently, the hands stay on the rims where they were.
 * @see ../steer.ts */
import type { Fix } from "../fix.ts";
import { controlsOf } from "../controls.ts";
import { clipOf, limbOf } from "../kit.ts";
import { steer } from "../steer.ts";

const fix: Fix = (asset, say) => {
  const controls = controlsOf(asset, [limbOf(asset, "arm-r", "rim-grip"), limbOf(asset, "arm-l", "rim-grip-l")]);
  for (const id of ["push-cycle", "ramp-roll"]) {
    const out = steer(asset, clipOf(asset, id), { controls: [controls.channel("lumbar", "angleDeg", 0.02, 1.5, { limit: 25 })], margin: 0.01, axes: "x", rule: true, passes: 8, after: controls.after, say });
    say(`${id}: ${out.failing} instant(s) refused, limb miss ${(out.miss * 1000).toFixed(2)} mm`);
  }
};

export default fix;
