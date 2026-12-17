/** 🧾️ Compares an activation instance's receipt digests with its module directories; usage: bun g3d-receipt-check.ts <instance-generation-dir>. */
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { activationComponentDigestV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🔖️identity/🟦️.ts";

const root = process.argv[2]!;
const receipt = JSON.parse(readFileSync(join(root, "activation", "🔣️receipt.json"), "utf8"));
const modules = readdirSync(join(root, "modules"));
for (const row of receipt.plugins) {
  const directory = modules.find(name => name.endsWith(row.pluginId));
  const digest = directory ? await activationComponentDigestV1(join(root, "modules", directory)) : "missing";
  console.log(row.pluginId, digest === row.artifactSha256 ? "match" : `MISMATCH receipt=${row.artifactSha256.slice(0, 12)} module=${String(digest).slice(0, 12)}`);
}
