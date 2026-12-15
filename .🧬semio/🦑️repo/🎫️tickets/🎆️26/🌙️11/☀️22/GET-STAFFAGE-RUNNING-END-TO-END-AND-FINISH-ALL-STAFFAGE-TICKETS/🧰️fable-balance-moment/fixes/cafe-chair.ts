/** 🪑️ An empty chair does not tip onto its rear feet by itself: a hand on the top rail tips it, holds it and lets it return. The hand is declared as a pin support for the whole clip, and the front feet leave the floor when the tilt begins (0.08 s, 1 mm up) and touch down when it ends (2.95 s), not half-way through it.
 * @see ./hold.ts */
import type { Fix } from "../declare.ts";
import { clipOf, hand, moveEvents, spans } from "./hold.ts";

const fix: Fix = (asset) => {
  hand(asset, "tip-hand", "back", { x: 0.433, y: 0 }, { en: "Hand on the top rail that tips the chair", de: "Hand an der oberen Rückenstrebe, die den Stuhl kippt" });
  const clip = clipOf(asset, "tip-back");
  spans(clip, [
    { anchor: "contact-front-left", fromS: 0, toS: 0.08 }, { anchor: "contact-front-left", fromS: 2.95, toS: 3 },
    { anchor: "contact-front-right", fromS: 0, toS: 0.08 }, { anchor: "contact-front-right", fromS: 2.95, toS: 3 },
    { anchor: "tip-hand", fromS: 0, toS: 3 },
  ]);
  moveEvents(clip, "contact-front-left", [0.08, 2.95]);
  moveEvents(clip, "contact-front-right", [0.08, 2.95]);
  clip.description = { en: "A hand on the top rail tips the chair back onto its rear feet, holds it there and lets it return; the front feet lift as the tilt begins and touch down again as it ends.", de: "Eine Hand an der oberen Rückenstrebe kippt den Stuhl auf die hinteren Füße, hält ihn dort und lässt ihn zurückkehren; die vorderen Füße heben ab, sobald das Kippen beginnt, und setzen wieder auf, wenn es endet." };
};

export default fix;
