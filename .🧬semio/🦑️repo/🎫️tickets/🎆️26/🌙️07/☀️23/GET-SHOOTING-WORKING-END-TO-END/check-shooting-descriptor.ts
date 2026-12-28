import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const root = resolve(process.argv[2] ?? process.cwd());
const owner = resolve(root, "🌎️hub/🧩️compositions/🎥️shooting/🧩️component");
const verifier = resolve(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts");
const pin = resolve(root, "🧰️framework/🔨️modules/🧾️app-channel/🔢️request-sequence/🟦️.ts");
const [{ verifySemanticDescriptorPairBytesV1 }, { APP_CHANNEL_VERSION }, json, pack] = await Promise.all([
  import(pathToFileURL(verifier).href),
  import(pathToFileURL(pin).href),
  readFile(resolve(owner, "🔣️.json")),
  readFile(resolve(owner, "🛂️.descriptor.semio")),
]);

const release = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(json));
if (release.executionProtocol?.appChannelVersion !== APP_CHANNEL_VERSION) {
  throw Error(`Shooting descriptor channel ${release.executionProtocol?.appChannelVersion} differs from repository pin ${APP_CHANNEL_VERSION}`);
}
const verified = verifySemanticDescriptorPairBytesV1(json, pack);
if (verified.pluginId !== "shooting" || verified.role !== "plugin" || verified.packageId !== "semio:shooting") {
  throw Error("The authored descriptor does not identify the Shooting plugin.");
}
console.log(JSON.stringify({
  pluginId: verified.pluginId,
  packageId: verified.packageId,
  version: verified.version,
  appChannelVersion: APP_CHANNEL_VERSION,
  semanticSha256: verified.semanticSha256,
  jsonSha256: createHash("sha256").update(json).digest("hex"),
  jsonBytes: json.byteLength,
  packBytes: pack.byteLength,
}));
