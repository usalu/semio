/** 🪜️ Closed, the centre of mass of the ladder lies 0.09 m behind its rear soles: it does not stand by itself, the hand that folds it holds it. That hand on the head of the ladder is declared as a pin support for the whole fold-up.
 * @see ./hold.ts */
import type { Fix } from "../declare.ts";
import { clipOf, hand, reword, spans } from "./hold.ts";

const fix: Fix = (asset) => {
  hand(asset, "fold-hand", "front-frame", { x: 1.8, y: 0 }, { en: "Hand on the head of the ladder", de: "Hand am Leiterkopf" });
  const clip = clipOf(asset, "fold-up");
  spans(clip, [{ anchor: "fold-hand", fromS: 0, toS: clip.durationS }]);
  reword(asset, "then the ladder stands closed on its sole edges.", "then the ladder stands closed on its sole edges, steadied by the hand on its head.");
  reword(asset, "danach steht die Leiter geschlossen auf ihren Sohlenkanten.", "danach steht die Leiter geschlossen auf ihren Sohlenkanten, von der Hand am Leiterkopf gehalten.");
};

export default fix;
