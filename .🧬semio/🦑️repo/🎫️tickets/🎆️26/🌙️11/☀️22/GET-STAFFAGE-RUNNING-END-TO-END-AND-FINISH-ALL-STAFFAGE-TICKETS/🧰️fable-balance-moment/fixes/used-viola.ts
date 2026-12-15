/** 🎻️ The lid does not swing shut by itself: a hand on its free edge swings it over the bow and zips it before the other takes the handle. That hand is declared as a pin support from the start of the clip until the handle grip takes over at 1.4 s; it also takes the couple that the blended hair tension of the turning bow leaves between the two lid positions.
 * @see ./hold.ts */
import type { Fix } from "../declare.ts";
import { clipOf, hand, spans } from "./hold.ts";

const fix: Fix = (asset) => {
  hand(asset, "lid-hand", "lid", { x: 0.25, y: 0, z: 0 }, { en: "Hand on the free edge of the lid", de: "Hand an der freien Deckelkante" });
  spans(clipOf(asset, "carry"), [{ anchor: "lid-hand", fromS: 0, toS: 1.4 }]);
};

export default fix;
