import { readFileSync } from "node:fs";
import { join } from "node:path";
import { staleDescriptorEmitterInputsV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🛠️emitter/🌡️freshness/🟦️.ts";

const workspace = join(import.meta.dirname, "../../../../../../../..");
const receipt = join(workspace, ".cache/b/p/m/browser/prototype/tools/descriptor-emitter", process.platform, "compilation/receipt.json");
const result = await staleDescriptorEmitterInputsV1(readFileSync(receipt, "utf8"), workspace);
console.log(`${result.stale.length} of ${result.checked} authored sources of the published emitter differ`);
for (const path of result.stale.slice(0, Number(process.argv[2] ?? 20))) console.log("  " + path);
