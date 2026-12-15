/** 🐕️ A trot stands on one diagonal pair of paws at a time: the support is a strip from the hind paw to the fore paw of the other side, and the body crosses it at 1.45 m/s. With the paws 68 and 73 mm beside the midline the strip under the centre of mass was 334 mm long for 330 mm of travel, and the keys carried the body up to 54 mm past its end before the next diagonal landed. A trotting dog sets its paws close under the midline: every paw now lands 11 mm further in (the strip under the centre of mass grows by about 80 mm), for the whole cycle, so no paw slides, and the body is steered along the strip over its planted paws.
 * @see ../steer.ts */
import type { Fix } from "../fix.ts";
import { controlsOf } from "../controls.ts";
import { anchorAt, clipOf, hold, limbOf, rekey } from "../kit.ts";
import { steer } from "../steer.ts";

const INWARD_M = 0.011;

const fix: Fix = (asset, say) => {
  const limbs = [limbOf(asset, "thigh-hn", "contact-hn"), limbOf(asset, "thigh-hf", "contact-hf"), limbOf(asset, "humerus-fn", "contact-fn"), limbOf(asset, "humerus-ff", "contact-ff")];
  const narrowed = rekey(asset, clipOf(asset, "trot-cycle"), null, (state) => limbs.reduce((miss, limb) => Math.max(miss, hold(asset, [limb], state, state.offsets, [0, 0, -Math.sign(anchorAt(asset, state.frames, limb.anchors[0]!)[2]) * INWARD_M])), 0));
  say(`trot-cycle: paws ${INWARD_M * 1000} mm further in, limb miss ${(narrowed.miss * 1000).toFixed(2)} mm`);
  const controls = controlsOf(asset, limbs);
  const out = steer(asset, narrowed.clip, { controls: [controls.move("body ahead", null, 0, -1, 15, 600, { limit: 0.06 })], margin: 0.004, axes: "x", rule: true, passes: 8, after: controls.after, say });
  say(`trot-cycle: ${out.failing} instant(s) refused, limb miss ${(out.miss * 1000).toFixed(2)} mm`);
};

export default fix;
