/** 🏗️ The steering wheels and the load rollers of the pallet truck stand on the ground in every pose and clip, but the pulling clip named only the feet: the 419 kg of truck, pallet and load behind the operative then had no support. Both contacts are supports of the structure (always in contact, never planted: they roll while the feet plant), as the assumptions of the asset already say.
 * @see ../supports.ts */
import type { Fix } from "../fix.ts";
import { declareSupports } from "../supports.ts";

const fix: Fix = (asset) => declareSupports(asset, ["steer-contact", "roller-contact"], "polyurethane", { "100": [0.02, 0.008], "200": [0.016, 0.016], "500": [0.036, 0.036] });

export default fix;
