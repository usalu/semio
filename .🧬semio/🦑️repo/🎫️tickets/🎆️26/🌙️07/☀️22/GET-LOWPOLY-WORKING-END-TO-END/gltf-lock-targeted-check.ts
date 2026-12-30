/** 🔎️ Rechecks only the new local dependency with the independent repository lock graph. */
import { join } from "node:path";
const root = process.cwd();
const { lockCheckV1 } = await import(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🔒️lock/🟦️.ts"));
const snapshot = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🧬️schema/📸️snapshot/📦️packages/🦀️rust/Cargo.toml";
const draco = "semio-s-artifact-stdio-gltf-draco";
const holders = ["✏️s", "✏️s/🔌️plugins/🀄️wfc/🏭️bridge", "✏️s/🧑‍💻dev/🧹️fixture-sweep"];
for (const holder of holders) {
  const findings = lockCheckV1(root, [snapshot], { holders: [holder] }).filter(row => row.detail.lock === holder + "/Cargo.lock" && (row.item === draco || row.item.endsWith(" -> " + draco)));
  if (findings.length) throw Error(JSON.stringify({ holder, findings }));
  console.log(holder + ": snapshot→Draco edge and package pass static lock graph");
}
