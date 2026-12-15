/** 🛴️ Trial, not landed (see the report of the lane for what it reached and why it stays out of the catalog). A scooter stands on a line: two tyre patches 40 mm wide. While the right foot is off the ground (between the kicks and when it steps onto the deck) the leg swings out to 0.27 m beside the deck and back, and nothing answered that swing: the zero-moment point left the tyre line by up to 47 mm. The trunk now leans against the swinging leg and the swing itself is eased while the foot is in the air; the hands stay on the grips and the planted foot where it stood.
 * @see ../steer.ts */
import type { Fix } from "../fix.ts";
import { controlsOf } from "../controls.ts";
import { clipOf, limbOf } from "../kit.ts";
import { steer } from "../steer.ts";

const AIR: readonly (readonly [number, number])[] = [[0.825, 1.125], [1.925, 2.6]];

const fix: Fix = (asset, say) => {
  const controls = controlsOf(asset, [limbOf(asset, "arm-l", "grip-l"), limbOf(asset, "arm-r", "grip-r")]);
  const out = steer(asset, clipOf(asset, "kick-start"), { controls: [controls.channel("torso", "abductionDeg", 0.05, 2, { limit: 10 }), controls.channel("thigh-r", "abductionDeg", 0.05, 2, { limit: 8, window: AIR })], from: 0.6, to: 2.8, margin: 0.004, axes: "xz", rule: true, passes: 8, after: controls.after, say });
  say(`kick-start: ${out.failing} instant(s) refused, limb miss ${(out.miss * 1000).toFixed(2)} mm`);
};

export default fix;
