import { checkAssetDetailed, checkAssetPooled } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/🟦️.ts";
import { CheckPool } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/🧵️pool/🟦️.ts";
import { catalogAssetsById } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧰️support/🧊️.ts";
let t = performance.now();
const lap = (n: string) => { console.log(n, ((performance.now() - t) / 1000).toFixed(1)); t = performance.now(); };
const asset = (await catalogAssetsById(["park-bench"])).get("park-bench")!; lap("load");
checkAssetDetailed(asset, { samples: 3 }); lap("sequential");
for (const size of [1, 2]) { const pool = new CheckPool(size); await checkAssetPooled(asset, { samples: 3 }, pool); lap(`pool${size}`); await checkAssetPooled(asset, { samples: 3 }, pool); lap(`pool${size} again`); await pool.close(); }
