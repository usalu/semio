/** 🔗️ The rule `volumes-connected` alone (the rule of the product, `checkVolumes` limited to it) for asset documents, one after the other in one process: `bun connected.ts <asset document json>…` prints one line per finding (`<id> <path>: <message>`) and `<id> connected` for a document without findings; the fast inner loop while joining parts, never the proof.
 * @see ../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🟦️.ts */
import { readFileSync } from "node:fs";
import { checkVolumes } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🟦️.ts";

for (const file of process.argv.slice(2)) {
  const asset = JSON.parse(readFileSync(file, "utf8")).asset;
  try {
    const findings = checkVolumes(asset, { rules: ["volumes-connected"] });
    for (const finding of findings) console.log(`${asset.id} ${finding.path}: ${finding.message.en}`);
    if (findings.length === 0) console.log(`${asset.id} connected`);
  } catch (error) {
    console.log(`${asset.id} ERROR ${(error as Error).message}`);
  }
}
