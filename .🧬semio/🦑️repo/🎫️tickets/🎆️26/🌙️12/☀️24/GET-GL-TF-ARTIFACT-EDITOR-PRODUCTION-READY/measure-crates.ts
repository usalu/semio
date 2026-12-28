/** 📏️ Measures the named manifests with the compiler admission's own closure counter, lib entry only. */
import { resolve } from "node:path";
import { limitsReadCrateV1, limitsMeasureCrateV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts";
const root = resolve(import.meta.dir, "../../../../../../..");
for (const manifest of process.argv.slice(2)) {
  const crate = limitsReadCrateV1(root, manifest);
  if (!crate) { console.log("unreadable", manifest); continue; }
  const closure = await limitsMeasureCrateV1(root, crate, { kinds: ["lib"], deferCompilerGenerated: false });
  console.log(crate.name, "lines", closure?.lines, "bytes", closure?.physical.bytes.value, "files", closure?.physical.files.value);
}
