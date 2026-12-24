/** 🧪️ Loads the repo tooling a start uses, under the sealed tooling preload, without running cargo: a skip whose anchor is gone throws, a file
 * the snapshot lacks is named. usage: SEMIO_TOOLING_ROOT=<root> PRELOAD=tooling-from-snapshot.ts repo tools exec --light bun -- <this file> */
import {join, resolve} from "node:path";

// `repo tools exec` drops BUN_OPTIONS, so the check loads the preload itself.
if (process.env.PRELOAD) await import(resolve(import.meta.dir, process.env.PRELOAD));
const live = resolve(import.meta.dir, "../../../../../../..");
for (const module of ["📜️script.ts", "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🟦️.ts", "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🏛️seal/🟦️.ts",
  "🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts"]) {
  await import(join(live, module));
  console.log("[serve-check] loaded", module);
}
process.exit(0);
