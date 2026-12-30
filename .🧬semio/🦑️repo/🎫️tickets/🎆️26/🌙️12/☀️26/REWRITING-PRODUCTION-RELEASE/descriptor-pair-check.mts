import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const root = process.cwd();
const inventory = await import("@semio-tech/repo-lib/inventory");
const build = await import("@semio-tech/framework-plugin/describe/component-build");
const channel = await import(pathToFileURL(resolve(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔖️channel-version/🟦️.ts")).href);
const pair = await import(pathToFileURL(resolve(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts")).href);
const taxonomy = inventory.loadCatalogTaxonomy();
const view = inventory.registryCatalogInputView(root, taxonomy);
const packages = inventory.discoverCatalogPackages(root, taxonomy, view);
const pin = channel.pinnedChannelVersion(root);
let current = 0, stale = 0, missing = 0;
for (const owner of packages.filter(p => p.lang === "🦀️rust" && p.ownerRel.endsWith("/🧩️component")).sort((a, b) => a.ownerRel.localeCompare(b.ownerRel))) {
  const json = `${owner.ownerRel}/${build.DESCRIPTOR_JSON_FILENAME}`;
  const pack = `${owner.ownerRel}/${build.DESCRIPTOR_PACK_FILENAME}`;
  if (!channel.channelVersionIsDescribeOutputV1(json, [{ ownerRel: owner.ownerRel, manifest: view.readText(owner.manifestPath) }])) continue;
  const kinds = [view.kind(json), view.kind(pack)];
  if (kinds.some(kind => kind !== "file")) {
    missing++;
    console.log(`missing ${owner.ownerRel}: JSON=${kinds[0] ?? "missing"} Pack=${kinds[1] ?? "missing"}`);
    continue;
  }
  try {
    const [jsonBytes, packBytes] = await Promise.all([readFile(resolve(root, json)), readFile(resolve(root, pack))]);
    const verified = pair.verifySemanticDescriptorPairBytesV1(jsonBytes, packBytes);
    if (verified.descriptor.executionProtocol?.appChannelVersion !== pin) throw Error(`Pack channel differs from pin ${pin}`);
    current++;
    console.log(`current ${owner.ownerRel}: channel=${pin} version=${verified.version}`);
  } catch (error) {
    stale++;
    console.log(`stale/invalid ${owner.ownerRel}: ${error instanceof Error ? error.message : String(error)}`);
  }
}
console.log(`pin=${pin} current=${current} stale/invalid=${stale} missing=${missing}`);
if (current + stale + missing === 0 || stale || missing) process.exitCode = 1;
