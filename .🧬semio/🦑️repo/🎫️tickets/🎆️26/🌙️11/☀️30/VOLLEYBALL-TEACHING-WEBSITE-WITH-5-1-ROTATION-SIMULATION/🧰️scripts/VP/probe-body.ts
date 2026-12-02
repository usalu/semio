/** 🧪️ Probe: writes the saved asset with its parts drawn from the body (drawFromBody) to a file for previews. bun probe-body.ts <out.json> */
import { loadHuman } from "../../../../☀️22/STAFFAGE-HUMAN-COLLECTION-WAVE/🧰️scripts/HW-07/lib.ts";
import { drawFromBody } from "./figure.ts";
const doc = await loadHuman("volleyball-player");
console.log(drawFromBody(doc.asset));
await Bun.write(process.argv[2]!, JSON.stringify(doc));
