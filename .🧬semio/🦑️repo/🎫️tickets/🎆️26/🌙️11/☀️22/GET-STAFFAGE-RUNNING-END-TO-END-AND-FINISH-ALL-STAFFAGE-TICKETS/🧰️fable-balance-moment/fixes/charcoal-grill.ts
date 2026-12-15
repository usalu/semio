/** 🔥️ The grill is lifted at the front handle and held tilted on its two wheels: the hand on the handle is the support that was missing (a pin for the whole loop), and the front foot stands on the ground at the two ends of the loop, where the grill is set down.
 * @see ./hold.ts */
import type { Fix } from "../declare.ts";
import { clipOf, hand, spans } from "./hold.ts";

const fix: Fix = (asset) => {
  hand(asset, "handle-hand", "bowl", { x: 0.33, y: 0.7 }, { en: "Hand on the front handle", de: "Hand am vorderen Griff" });
  spans(clipOf(asset, "tilt-on-wheels"), [
    { anchor: "leg-front", fromS: 0, toS: 0.05 }, { anchor: "leg-front", fromS: 5.95, toS: 6 },
    { anchor: "handle-hand", fromS: 0, toS: 6 },
  ]);
};

export default fix;
