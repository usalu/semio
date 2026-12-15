/** 🛹️ Trial, not landed (see the report of the lane for what it reached and why it stays out of the catalog). In an ollie the rider stamps the tail down: from 0.40 s the board stands on its rear wheels alone, a patch 20 mm long, and from 0.57 s on the tail. The keys left the rider over the middle of the deck, 0.2 m ahead of the rear axle, where nothing carries. The hips now shift back over the rear truck for the pop and return in the flight, with both feet where they stood on the deck. The 80 ms on the tail stay refused: the tail is 0.21 m behind the rear axle, further than the rider can stand, and in a real ollie the rider is already off the deck then, which an asset without inertial forces cannot say.
 * @see ../steer.ts */
import type { Fix } from "../fix.ts";
import { controlsOf } from "../controls.ts";
import { clipOf, limbOf } from "../kit.ts";
import { steer } from "../steer.ts";

const fix: Fix = (asset, say) => {
  const clip = clipOf(asset, "ollie");
  const controls = controlsOf(asset, [limbOf(asset, "thigh-l", "contact-l"), limbOf(asset, "thigh-r", "contact-r")]);
  const out = steer(asset, clip, { controls: [controls.channel("hip-shift", "dx", 3, 60, { limit: 0.215, window: [[0.2, 0.95]] })], margin: 0.002, axes: "x", rule: true, passes: 6, after: controls.after, say });
  say(`ollie: ${out.failing} instant(s) refused, limb miss ${(out.miss * 1000).toFixed(2)} mm`);
};

export default fix;
