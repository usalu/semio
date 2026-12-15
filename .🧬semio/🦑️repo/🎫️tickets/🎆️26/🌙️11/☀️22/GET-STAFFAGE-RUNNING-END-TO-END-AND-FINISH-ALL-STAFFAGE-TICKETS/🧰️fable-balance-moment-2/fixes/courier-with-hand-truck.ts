/** 🛒️ The wheels of the hand truck stand on the ground in every pose and clip, but the walking clip named only the feet: the 49 kg of truck and parcels ahead of the courier then had no support and the feet alone were asked for the whole moment. The two wheel contacts are supports of the structure (always in contact, never planted: they roll while the feet plant), as the assumptions of the asset already say. What stays refused is the middle of each swing: with both hands on the truck no arm swings against the leg, which asks the one standing ball and the wheels for 37 N·m about the vertical, 9 more than their torsional friction gives.
 * @see ../supports.ts */
import type { Fix } from "../fix.ts";
import { declareSupports } from "../supports.ts";

const fix: Fix = (asset) => declareSupports(asset, ["wheel-contact-l", "wheel-contact-r"], "steel-tube");

export default fix;
