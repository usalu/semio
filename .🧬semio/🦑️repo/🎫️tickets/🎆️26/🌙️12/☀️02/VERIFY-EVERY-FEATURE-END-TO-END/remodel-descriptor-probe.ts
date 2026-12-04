import { readFile } from "node:fs/promises";
import { decodePackValue, encodePackValue } from "../../../../../../../🧰️framework/🔨️modules/🎁️packs/🟦️.ts";
import { verifySemanticDescriptorPairBytesV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts";
import { finalizePluginDescriptor } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🛂️descriptor/🟦️.ts";
const dir = "🌎️hub/🧩️compositions/📸️remodel/🧩️component/";
const pack = await readFile(dir+"🛂️.descriptor.semio");
const json = await readFile(dir+"🔣️.json");
try { verifySemanticDescriptorPairBytesV1(json, pack); console.log("initial accepted"); } catch (e) { console.log("initial:", String(e)); }
const v = decodePackValue(pack) as any;
console.log("packed label:", JSON.stringify(v.manifest.label));
v.manifest.label = {native:{en:"Remodel",de:"Umbau"},reuse:{en:"Remodel",de:"Umbau"}};
const candidate = finalizePluginDescriptor(encodePackValue(v), "remodel");
try { const out = verifySemanticDescriptorPairBytesV1(Buffer.from(candidate.json), candidate.pack); console.log("candidate accepted:", out.pluginId, out.semanticSha256); } catch (e) { console.log("candidate:", String(e)); }

const { decodeRegistryDescriptorV1 } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🧬️schema/🟦️.ts");
try { decodeRegistryDescriptorV1(Buffer.from(candidate.json)); console.log("registry accepted"); } catch (e) { console.log("registry:", String(e)); }

if (process.argv.includes("--write")) {
  const { writeFile } = await import("node:fs/promises");
  const { decodeDescriptorPairBytesV1 } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts");
  const assert = (await import("node:assert/strict")).default;
  const before = decodeDescriptorPairBytesV1(json, pack);
  const old = before.record.manifest.label;
  const next = JSON.parse(candidate.json);
  next.manifest.label = old;
  assert.deepEqual(next, before.record);
  const builder = await readFile("🌎️hub/🧩️compositions/📸️remodel/🦀️.rs", "utf8");
  assert.ok(builder.includes('.label(semio_plugin::LocalizedLabel::native("Remodel", "Umbau"))'));
  verifySemanticDescriptorPairBytesV1(Buffer.from(candidate.json), candidate.pack);
  decodeRegistryDescriptorV1(Buffer.from(candidate.json));
  assert.deepEqual(await readFile(dir+"🛂️.descriptor.semio"), pack);
  assert.deepEqual(await readFile(dir+"🔣️.json"), json);
  await writeFile(dir+"🛂️.descriptor.semio", candidate.pack);
  await writeFile(dir+"🔣️.json", candidate.json);
  console.log("Published canonical pair with the source builder label.");
}
