import { createHash } from "node:crypto";
import { join, resolve } from "node:path";
import { parseComponentReceiptV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🧬️schema/🟦️.ts";

const [directory, linkedComponent] = process.argv.slice(2);
if (!directory) throw new Error("Provide the managed Note browser module directory");
const root = resolve(directory);
const sha256 = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
const read = (name: string) => Bun.file(join(root, name));
const receiptBytes = await read("🧾️receipt.json").bytes();
const receipt = parseComponentReceiptV1(new TextDecoder().decode(receiptBytes));
if (receipt.profile !== "release" || receipt.target !== "wasm32-wasip2" || receipt.pluginId !== "note" || receipt.packageId !== "semio:note") {
  throw new Error("The managed receipt is not the Note browser release");
}
const [descriptorBytes, descriptor, sources, transpile, index] = await Promise.all([
  read("🛂️.descriptor.semio").bytes(), read("🔣️.json").json(), read("🧾️sources.json").json(),
  read("🧾️transpile.json").json(), read(".semio-artifact.json").json(),
]);
const receiptSha = sha256(receiptBytes);
if (descriptor.packageId !== receipt.packageId || sha256(descriptorBytes) !== receipt.semanticDescriptorSha256 ||
    sources.schema !== "semio.plugin.component-sources/v1" || sources.sourceTreeDigest !== receipt.sourceTreeDigest ||
    transpile.version !== 1 || transpile.profile !== receipt.profile ||
    transpile.componentReceiptSha256 !== receiptSha || transpile.rawComponentSha256 !== receipt.wasmSha256) {
  throw new Error("Note browser metadata differs from the component receipt");
}
const mustIndex = [
  "🧾️receipt.json", "🛂️.descriptor.semio", "🔣️.json", "🧾️sources.json", "🧾️transpile.json",
  "🌉️bridge.js", "semio_hub_note_component.js",
];
if (index.version !== 1 || typeof index.owner !== "string" || !Array.isArray(index.files) ||
    !mustIndex.every((name) => index.files.includes(name))) {
  throw new Error("Managed Note browser module index is incomplete");
}
const cores = index.files.filter((name: unknown): name is string =>
  typeof name === "string" && /^semio_hub_note_component\.core(?:[0-9]+)?\.wasm$/u.test(name));
if (!cores.includes("semio_hub_note_component.core.wasm")) throw new Error("Note's primary browser core module is absent");
for (const name of mustIndex) if (!await read(name).exists()) throw new Error(`Missing indexed Note file ${name}`);
for (const core of cores) {
  const magic = Buffer.from(await read(core).slice(0, 8).bytes()).toString("hex");
  if (magic !== "0061736d01000000") throw new Error(`Invalid WebAssembly core header in ${core}`);
}
if (linkedComponent) {
  const component = Bun.file(linkedComponent);
  const magic = Buffer.from(await component.slice(0, 8).bytes()).toString("hex");
  if (magic !== "0061736d0d000100" || component.size !== receipt.wasmBytes) throw new Error("The linked Note component format or size differs");
  const hash = createHash("sha256");
  for await (const chunk of component.stream()) hash.update(chunk);
  if (hash.digest("hex") !== receipt.wasmSha256) throw new Error("The linked Note component differs from the managed receipt");
}

console.log({
  directory: root,
  owner: index.owner,
  packageId: receipt.packageId,
  profile: receipt.profile,
  target: receipt.target,
  receiptSha256: receiptSha,
  sourceTreeDigest: receipt.sourceTreeDigest,
  componentSha256: receipt.wasmSha256,
  linkedBytesChecked: Boolean(linkedComponent),
  cores: cores.map((name: string) => ({ name, bytes: read(name).size })),
});
