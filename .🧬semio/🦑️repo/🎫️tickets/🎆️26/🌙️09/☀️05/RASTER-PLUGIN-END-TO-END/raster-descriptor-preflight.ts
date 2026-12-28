import { createHash } from "node:crypto";
import { lstatSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { isDeepStrictEqual } from "node:util";
import { verifySemanticDescriptorPairBytesV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts";
import { parseComponentReceiptV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🧬️schema/🟦️.ts";
import { parseComponentSourcesV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts";

const digest = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
const equal = (a: Uint8Array, b: Uint8Array) => Buffer.from(a).equals(Buffer.from(b));
function read(path: string, maximum: number): Buffer {
  const info = lstatSync(path);
  if (!info.isFile() || info.isSymbolicLink() || info.size === 0 || info.size > maximum) throw Error(`Invalid bounded regular file: ${path}`);
  const bytes = readFileSync(path);
  if (bytes.length !== info.size) throw Error(`File changed while reading: ${path}`);
  return bytes;
}

/** 🔎️ Compares a browser module and authored descriptor without claiming artifact custody. */
export function inspectRasterDescriptorV1(browser: string, owner: string) {
  const files = [join(owner, "🔣️.json"), join(owner, "🛂️.descriptor.semio"), join(browser, "🔣️.json"), join(browser, "🛂️.descriptor.semio"), join(browser, "🧾️receipt.json"), join(browser, "🧾️sources.json")];
  const limits = [8 << 20, 8 << 20, 8 << 20, 8 << 20, 4096, 64 << 20];
  const before = files.map((path, i) => read(path, limits[i]!));
  const [ownerJson, ownerPack, browserJson, browserPack, receiptBytes, sourceBytes] = before as [Buffer, Buffer, Buffer, Buffer, Buffer, Buffer];
  const ownerChannel = JSON.parse(ownerJson.toString("utf8"))?.executionProtocol?.appChannelVersion;
  const browserChannel = JSON.parse(browserJson.toString("utf8"))?.executionProtocol?.appChannelVersion;
  const receipt = parseComponentReceiptV1(receiptBytes.toString("utf8"));
  const sources = parseComponentSourcesV1(sourceBytes.toString("utf8"));
  let authored: ReturnType<typeof verifySemanticDescriptorPairBytesV1>, emitted: ReturnType<typeof verifySemanticDescriptorPairBytesV1>;
  try {
    authored = verifySemanticDescriptorPairBytesV1(ownerJson, ownerPack);
    emitted = verifySemanticDescriptorPairBytesV1(browserJson, browserPack);
  } catch (error) { throw Error(`Descriptor pair invalid (owner channel ${ownerChannel}, browser channel ${browserChannel}): ${error instanceof Error ? error.message : String(error)}`); }
  if (authored.pluginId !== "raster" || emitted.pluginId !== "raster" || authored.packageId !== "semio:raster" || emitted.packageId !== "semio:raster") throw Error("Descriptor identity differs from Raster");
  if (receipt.pluginId !== "raster" || receipt.packageId !== "semio:raster" || receipt.profile !== "release") throw Error("Component receipt is not Raster release");
  if (digest(browserPack) !== receipt.semanticDescriptorSha256 || emitted.semanticSha256 !== receipt.semanticDescriptorSha256) throw Error("Browser descriptor does not match component receipt");
  if (sources.sourceTreeDigest !== receipt.sourceTreeDigest) throw Error("Component sources do not match receipt");
  if (!isDeepStrictEqual(JSON.parse(ownerJson.toString("utf8")), JSON.parse(browserJson.toString("utf8")))) throw Error(`Descriptor JSON differs (owner channel ${ownerChannel}, browser channel ${browserChannel})`);
  if (!equal(ownerPack, browserPack)) throw Error(`Descriptor pack differs (owner ${authored.semanticSha256}, browser ${emitted.semanticSha256})`);
  files.forEach((path, i) => { if (!equal(before[i]!, read(path, limits[i]!))) throw Error(`File changed during comparison: ${path}`); });
  return { pluginId: receipt.pluginId, packageId: receipt.packageId, profile: receipt.profile, ownerChannel, browserChannel, semanticSha256: emitted.semanticSha256, sourceTreeDigest: receipt.sourceTreeDigest, wasmSha256: receipt.wasmSha256, jsonEqual: true, packEqual: true, custody: "unheld-point-in-time", wasmBytesVerified: false, liveSourcesVerified: false };
}

if (import.meta.main) {
  try {
    if (process.argv.length !== 4) throw Error("Usage: raster-descriptor-preflight.ts <browser-module-directory> <authored-owner-directory>");
    console.log(JSON.stringify(inspectRasterDescriptorV1(resolve(process.argv[2]!), resolve(process.argv[3]!))));
  } catch (error) { console.error(`Raster descriptor preflight: ${error instanceof Error ? error.message : String(error)}`); process.exitCode = 1; }
}
