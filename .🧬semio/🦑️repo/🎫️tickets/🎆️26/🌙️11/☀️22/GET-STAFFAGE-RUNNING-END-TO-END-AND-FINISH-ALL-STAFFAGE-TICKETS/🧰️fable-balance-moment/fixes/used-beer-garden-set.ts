/** 🍺️ Between two keys a bench or the table is on its way from the stack into the hands, or from the hands onto its feet, and for these 1.2 s nothing was declared to carry it. The hands (pin supports at both ends, one hand of each of the two people) hold each piece from the key at which it leaves its rest to the key at which it stands: front bench 1.2 to 6.0 s, rear bench 4.8 to 10.8 s, table 9.6 to 14.4 s; in the maintenance clip the table stays in the hands until it lies on the benches at 6.0 s.
 * @see ./hold.ts */
import type { Fix } from "../declare.ts";
import { clipOf, spans } from "./hold.ts";

const pair = (stem: string, fromS: number, toS: number) => ["r", "l"].map((side) => ({ anchor: `${stem}-hand-${side}`, fromS, toS }));

const fix: Fix = (asset) => {
  spans(clipOf(asset, "unfold"), [...pair("bench-front", 1.2, 6), ...pair("bench-rear", 4.8, 10.8), ...pair("table", 9.6, 14.4)]);
  spans(clipOf(asset, "maintenance"), pair("table", 1.5, 6));
};

export default fix;
