/** 🧳️ The static Hub preconditions of the two-person run, read from a source copy. Usage: bun <this file> <copy root> <packages> */
import { existsSync } from "node:fs";
import { join } from "node:path";

const [root, packages] = process.argv.slice(2);
const selection = await import(join(root, "🌎️hub/🏗️bootstrap/🧾️provenance/🧭️bootstrap-selection/🟦️.ts"));
const report = await import(join(root, "✏️s/🔌️plugins/📸️remodel/🧪️tests/🌐️browser/📋️report/🟦️.ts"));
for (const id of ["import-images", "import-jpeg", "import-corrupt", "import-video"]) for (const path of report.remodelInputsV1(root, id)) console.log(existsSync(path) ? "input ok" : "input MISSING " + path);
try {
  selection.trustedBootstrapPreflightDescriptorsV1(root, selection.trustedBootstrapSelectPackages(packages));
  console.log("descriptors ok " + packages);
} catch (error) {
  console.log("descriptors refused: " + (error as Error).message);
}
