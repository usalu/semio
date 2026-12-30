import { resolve } from "node:path";
import { limitsMeasureCrateV1, limitsReadCrateV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts";

const [workspace, ...arguments_] = process.argv.slice(2);
const manifests: string[] = arguments_[0]?.startsWith("@") && arguments_.length === 1
  ? await Bun.file(arguments_[0].slice(1)).json()
  : arguments_;
if (!workspace || manifests.length === 0) throw Error("Provide a workspace and repository-relative Cargo manifests.");
const root = resolve(workspace);
const productionOnly = process.env.SEMIO_RELEASE_PRODUCTION_ONLY === "1";
for (const manifest of manifests) {
  const unit = limitsReadCrateV1(root, manifest);
  if (!unit) throw Error("Could not read " + manifest);
  for (const kinds of (productionOnly ? [["lib","bin"]] : [["lib","bin"],["lib-test"]]) as readonly (readonly ("lib" | "bin" | "lib-test")[])[]) {
    const found = await limitsMeasureCrateV1(root, unit, { kinds });
    if (!found) { console.log(JSON.stringify({ crate: unit.name, kinds, unavailable: true })); continue; }
    if (!productionOnly || Object.values(found.source).some(value => value.value >= value.limit * 0.9)) {
      console.log(JSON.stringify({ crate: unit.name, kinds, source: found.source, embedded: found.embedded }));
    }
  }
}
if (productionOnly) console.log(JSON.stringify({ manifests: manifests.length, mode: "production" }));
