/** 🔖️ Re-pins the six Norm descriptor pairs using the canonical exact pack codec. */
import { readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { decodePackValue, encodePackValue, isPackInteger, isPackMap, packInt, packUInt } from "../../../../../../../🧰️framework/🔨️modules/🎁️packs/🟦️.ts";
import { decodeDescriptorPairBytesV1, verifySemanticDescriptorPairBytesV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts";

const root = resolve(import.meta.dir, "../../../../../../..");
const catalog = JSON.parse(readFileSync(resolve(root, "🏢️semio-tech/📕️norms/📇️catalog/🔣️.json"), "utf8"));
const owners: string[] = catalog.contributions.flatMap((entry: { packageRoots: string[] }) => entry.packageRoots);
if (owners.length !== 6) throw Error("Expected six Norm owners");
const pairs = owners.map(owner => {
  const jsonPath = resolve(root, owner, "🔣️.json"), packPath = resolve(root, owner, "🛂️.descriptor.semio");
  const jsonBytes = readFileSync(jsonPath), packBytes = readFileSync(packPath);
  const { record } = decodeDescriptorPairBytesV1(jsonBytes, packBytes);
  const packed = decodePackValue(packBytes);
  if (record.executionProtocol.appChannelVersion !== 28 || !isPackMap(packed) || !isPackMap(packed.executionProtocol)) throw Error(`${owner}: expected channel 28`);
  const old = packed.executionProtocol.appChannelVersion;
  if (!isPackInteger(old) || old.value !== 28n) throw Error(`${owner}: expected an exact channel integer`);
  const protocol = { ...packed.executionProtocol, appChannelVersion: old.kind === "uint" ? packUInt(29n) : packInt(29n) };
  const encoded = encodePackValue({ ...packed, executionProtocol: protocol });
  const json = Buffer.from(jsonBytes.toString("utf8").replace(/("appChannelVersion"\s*:\s*)28\b/, (_, prefix) => `${prefix}29`));
  const result = verifySemanticDescriptorPairBytesV1(json, encoded);
  console.log(`${result.pluginId} ${result.semanticSha256}`);
  return { jsonPath, packPath, json, encoded };
});
for (const pair of pairs) { writeFileSync(pair.jsonPath, pair.json); writeFileSync(pair.packPath, pair.encoded); }
