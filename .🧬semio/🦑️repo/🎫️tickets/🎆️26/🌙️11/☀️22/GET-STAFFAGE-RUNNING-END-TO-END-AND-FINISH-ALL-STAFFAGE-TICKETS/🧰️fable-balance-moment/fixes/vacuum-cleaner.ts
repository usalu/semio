/** 🧹️ The nozzle leaves the floor twice (taken out of the parking clip, put back): the hand on the hose grip carries wand and nozzle then and guides them while vacuuming. The hand is declared as a pin support from the moment the nozzle is taken until it is parked again.
 * @see ./hold.ts */
import type { Fix } from "../declare.ts";
import { clipOf, hand, spans } from "./hold.ts";

const fix: Fix = (asset) => {
  hand(asset, "grip-hand", "grip", { x: 0.1, y: 0 }, { en: "Hand on the hose grip", de: "Hand am Schlauchgriff" });
  spans(clipOf(asset, "run-and-park"), [{ anchor: "grip-hand", fromS: 0.9, toS: 609.1 }]);
};

export default fix;
