/** 🌳️ Tilted on its rear feet the chair is held by the hands on the rolled back top: between the standing chair and the balanced drag the authored hand force (30 N back, 50 N up) is only blended in, so the hands are declared as a pin support from the tilt to the set-down and give what the blend lacks.
 * @see ./hold.ts */
import type { Fix } from "../declare.ts";
import { clipOf, hand, spans } from "./hold.ts";

const fix: Fix = (asset) => {
  hand(asset, "drag-hold", "back", { x: 0.392, y: 0.007, z: 0 }, { en: "Hands holding the rolled back top while the chair is tilted, dragged and set down", de: "Hände halten die gerollte Rückenoberkante beim Kippen, Ziehen und Absetzen" });
  spans(clipOf(asset, "drag-and-recline"), [{ anchor: "drag-hold", fromS: 0.8, toS: 5.6 }]);
};

export default fix;
