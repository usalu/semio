/** 🧾️ Audits every Shooting mutation leaf payload schema with the framework's TypeScript input reader. */
import { Glob } from "bun";
import { mutationInputAudit } from "../../../../../../../🧰️framework/🔨️modules/🛂️manifest/📥️mutation-input-schema/🟦️.ts";

const root = new URL("../../../../../../../", import.meta.url).pathname;
const base = decodeURIComponent(root) + "✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/";
const documents = new Map<string, unknown>();
for await (const path of new Glob("**/🔣️.json").scan({ cwd: decodeURIComponent(root) + "🧰️framework", absolute: true })) {
  if (!path.includes("🧬️schema") || path.includes("node_modules")) continue;
  const document = await Bun.file(path).json().catch(() => undefined);
  if (document?.$id) documents.set(document.$id, document);
}
const artifact = await Bun.file(base + "🔣️.json").json();
documents.set(artifact.$id, artifact);
let leaves = 0;
let findings = 0;
for (const relative of new Glob("*/🧬️schema/🔣️.json").scanSync({ cwd: base + "🧬️mutations" })) {
  leaves++;
  const audit = mutationInputAudit(await Bun.file(base + "🧬️mutations/" + relative).json(), (id) => documents.get(id));
  for (const finding of audit.findings) {
    findings++;
    console.log(relative.split("/")[0], finding.code, finding.pointer, finding.message);
  }
}
console.log(`leaves=${leaves} findings=${findings}`);
