import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { mkdir, readFile } from "node:fs/promises";
import { join, resolve, sep } from "node:path";
import { pdfCustodyNames, validatePdfCustody } from "./pdf-custody.ts";

const root = process.cwd();
const generated = join(import.meta.dir, "🗑️generated");
const [custodyArgument, describedArgument] = process.argv.slice(2);
if (!custodyArgument || !describedArgument || process.argv.length !== 4) {
  throw new Error("Provide the completed PDF custody and descriptor directories");
}
const custody = resolve(custodyArgument);
const described = resolve(describedArgument);
if (![custody, described].every(path => path.startsWith(generated + sep))) {
  throw new Error("Both directories must be inside the ticket generated folder");
}

const files = validatePdfCustody(JSON.parse(await readFile(join(custody, "receipt.json"), "utf8")));
const expected = pdfCustodyNames.slice(0, 4);
for (const file of files) {
  const digest = createHash("sha256");
  for await (const chunk of createReadStream(join(custody, file.name))) digest.update(chunk);
  if (digest.digest("hex") !== file.sha256) throw new Error("Captured component changed " + file.name);
}

const emitter = join(root, ".cache/b/p/m/browser/prototype/tools/descriptor-emitter", process.platform,
  process.platform === "win32" ? "semio-plugin-describe.exe" : "semio-plugin-describe");
await mkdir(described, { recursive: true });
const child = Bun.spawn([emitter, "describe", join(custody, expected[0]), "--out", described], {
  cwd: root, stdin: "ignore", stdout: "inherit", stderr: "inherit",
});
const cancel = (signal: "SIGINT" | "SIGTERM") => child.kill(signal);
process.on("SIGINT", cancel).on("SIGTERM", cancel);
try {
  const exit = await child.exited;
  if (exit !== 0) throw new Error("The native descriptor emitter exited " + exit);
} finally {
  process.off("SIGINT", cancel).off("SIGTERM", cancel);
}

const plugin = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin");
const { componentStageTargetV1 } = await import(join(plugin, "🖨️describe/🧩️component-stage/🟦️.ts"));
const { verifySemanticDescriptorPairBytesV1 } = await import(join(plugin, "📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts"));
const target = componentStageTargetV1(root, "🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/📘️pdf/🧩️component/📦️packages/🦀️rust/Cargo.toml");
const jsonName = "🔣️.json", packName = "🛂️.descriptor.semio";
const [json, pack, ownerJson, ownerPack] = await Promise.all([
  readFile(join(described, jsonName)), readFile(join(described, packName)),
  readFile(join(target.ownerRoot, jsonName)), readFile(join(target.ownerRoot, packName)),
]);
const pair = verifySemanticDescriptorPairBytesV1(json, pack);
if (pair.pluginId !== "stdio-pdf" || !json.equals(ownerJson) || !pack.equals(ownerPack)) {
  throw new Error("The native PDF descriptor pair must equal the committed pair");
}
console.log(JSON.stringify({ components: expected.length, jsonBytes: json.length, packBytes: pack.length, described }));
