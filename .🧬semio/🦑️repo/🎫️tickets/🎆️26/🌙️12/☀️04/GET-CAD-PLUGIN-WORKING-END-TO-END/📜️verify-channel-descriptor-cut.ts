import { readFileSync } from "node:fs";
import { discoverCatalogPackages, loadCatalogTaxonomy, registryCatalogInputView } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📇️inventory/🟦️.ts";
import { channelVersionDescriptorSourcesV1, pinnedChannelVersion, staleChannelDescribeOutputsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔖️channel-version/🟦️.ts";

const root = process.argv[2];
if (!root) throw Error("Exact held source root required");
const taxonomy = loadCatalogTaxonomy(), view = registryCatalogInputView(root, taxonomy);
const descriptors = channelVersionDescriptorSourcesV1(discoverCatalogPackages(root, taxonomy, view), view);
const manifest = JSON.parse(readFileSync(root + ".manifest.json", "utf8")) as { entries: Record<string, unknown> };
const observed = Object.keys(manifest.entries).filter(path => path.endsWith("/🧩️component/🔣️.json"));
const actual = new Set(descriptors.map(row => row.path)), captured = new Set(observed);
const missing = observed.filter(path => !actual.has(path)), extra = [...actual].filter(path => !captured.has(path));
const stale = staleChannelDescribeOutputsV1(descriptors, pinnedChannelVersion(root));
console.log(JSON.stringify({ descriptors: actual.size, captured: captured.size, missing, extra, stale }));
if (missing.length || extra.length || stale.length || !descriptors.length) process.exitCode = 1;
