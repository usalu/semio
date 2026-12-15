/** 🚴️ The legs of the rider were solved onto the pedals key by key, and at eight keys of the pedalling cycle the solver left a key out of line by half a degree: the jolt this puts into thighs and shanks throws the zero-moment point 25 mm sideways, 5 mm past the 40 mm tyre patch. The leg keys of the cycle are smoothed with a five-key cubic, which moves no key that lies on a smooth run. The one refused instant of the braking clip (0.1 s, where its linear first tenth of a second meets the smooth rest) is left: easing the first key smoothly starts the bicycle from rest and is far worse.
 * @see ../smooth.ts */
import type { Fix } from "../fix.ts";
import { clipOf } from "../kit.ts";
import { smoothKeys } from "../smooth.ts";

const fix: Fix = (asset, say) => {
  const out = smoothKeys(asset, clipOf(asset, "pedal-cycle"), ["thigh-l", "shank-l", "foot-l", "thigh-r", "shank-r", "foot-r"], 2);
  say(`pedal-cycle: largest change ${Object.entries(out.changed).map(([channel, most]) => `${channel} ${most.toFixed(3)}`).join(", ")}`);
};

export default fix;
