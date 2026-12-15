import { checkAssetDetailed, checkAssetPooled } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/🟦️.ts";
import { CheckPool } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/🧵️pool/🟦️.ts";
import { catalogAssetsById } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧰️support/🧊️.ts";
const asset = (await catalogAssetsById(["park-bench"])).get("park-bench")!;
checkAssetDetailed(asset, { samples: 3 });
console.log("sequential done");
const pool = new CheckPool(1);
const t = performance.now();
setTimeout(() => { console.log("giving up", (performance.now() - t) / 1000); process.exit(1); }, 60000);
try {
const r = await checkAssetPooled(asset, { samples: 3 }, pool);
console.log("ok", r.problems.length);
} catch (e) { console.log("rejected", String(e).slice(0, 400)); }
await pool.close();
process.exit(0);
