import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { join, posix, resolve } from "node:path";
import { isDeepStrictEqual } from "node:util";
import { parseComponentSourceOwnerV1 } from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🔎️discovery/🟦️.ts";
import { componentModuleOwnerV1 } from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📦️deployment/🟦️.ts";
import { readGeneratedCatalogProjection } from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📖️catalog-view/🟦️.ts";
import { catalogReceiptCurrentV1, readCatalogReceiptV1, type CatalogObservationV1 } from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🧾️catalog-receipt/🟦️.ts";
import { verifyBrowserReceiptV1, type BrowserReceiptV1 } from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧾️browser-receipt/🟦️.ts";
import { normsCatalogPublicationV1 } from "../🟦️.ts";
import { normsCatalogDescriptorViewV1 } from "../🌳️descriptor-view/🟦️.ts";

/** 🧾️ Requires the descriptor observed by the catalog render to be the exact receipt-bound browser descriptor. */
export function requireNormsDescriptorBindingV1(observations: readonly CatalogObservationV1[], descriptorPath: string, receipt: BrowserReceiptV1): void {
  const inputs = observations.filter(([kind, path]) => kind === "bytes" && path === descriptorPath);
  const files = receipt.files.filter(file => file.path === "🔣️.json");
  if (inputs.length !== 1 || files.length !== 1 || inputs[0]![2] !== files[0]!.sha256) throw Error(`Catalog descriptor is not the browser receipt descriptor: ${descriptorPath}`);
}

/** 🔐️ Verifies a Norms catalog and all selected browser artifacts against the caller's held source-cut identity. The caller retains the source and artifact holds until consumption and rechecks them before publication. */
export async function verifyNormsCatalogBindingV1(input: Readonly<{ sourceRoot: string; catalogRoot: string; moduleRoot: string; sourceCutDigest: string; descriptors?: ReadonlyMap<string, Uint8Array>; signal?: AbortSignal }>) {
  const { sourceRoot, catalogRoot, moduleRoot, sourceCutDigest, descriptors, signal } = input;
  if (!/^[a-f0-9]{64}$/u.test(sourceCutDigest) || [sourceRoot, catalogRoot, moduleRoot].some(path => resolve(path) !== path)) throw Error("Absolute roots and an explicit source-cut digest are required");
  const publication = normsCatalogPublicationV1(), view = normsCatalogDescriptorViewV1(sourceRoot, descriptors);
  const current = () => catalogReceiptCurrentV1(sourceRoot, catalogRoot, view);
  signal?.throwIfAborted();
  if (!current()) throw Error("Norms catalog receipt is absent or stale");
  const receipt = readCatalogReceiptV1(sourceRoot, catalogRoot)!;
  if (!isDeepStrictEqual(JSON.parse(readFileSync(join(catalogRoot, "📣️publication.json"), "utf8")), publication)) throw Error("Norms catalog publication scope differs");
  const projection = readGeneratedCatalogProjection(catalogRoot), entries = projection.entries;
  const expected = publication.contributions.flatMap(row => row.packageRoots).map(root => `${root}/📦️packages/🦀️rust`).sort();
  if (!isDeepStrictEqual(entries.map(row => row.cratePath).sort(), expected) || new Set(entries.map(row => row.pluginId)).size !== entries.length) throw Error("Norms catalog component roots differ");
  const ids = new Set(entries.map(row => row.pluginId));
  if (projection.playgrounds.some(row => !ids.has(row.pluginId) || row.guests?.some(id => !ids.has(id)) || entries.find(entry => entry.pluginId === row.pluginId)?.cratePath !== row.cratePath) || entries.some(entry => !projection.playgrounds.some(row => row.pluginId === entry.pluginId))) throw Error("Norms playground roots differ from selected components");
  const browserFiles: [string, [string, number, string][]][] = [];
  for (const row of entries) {
    signal?.throwIfAborted();
    const manifestPath = `${row.cratePath}/Cargo.toml`;
    if (receipt.inputs.filter(([kind, path]) => kind === "text" && path === manifestPath).length !== 1) throw Error(`${row.pluginId}: source manifest was not observed`);
    const source = parseComponentSourceOwnerV1(join(sourceRoot, row.cratePath, "Cargo.toml"), sourceRoot, view);
    if (["pluginId", "packageId", "packageName", "cratePath", "directoryName", "role"].some(key => source[key as keyof typeof source] !== row[key as keyof typeof source]) || !isDeepStrictEqual(source.dependsOn, row.dependsOn) || row.dependsOn.some(id => !ids.has(id))) throw Error(`${row.pluginId}: source identity or dependency closure differs`);
    const directory = join(moduleRoot, row.directoryName), marker = JSON.parse(readFileSync(join(directory, ".semio-artifact.json"), "utf8"));
    const browser = JSON.parse(readFileSync(join(moduleRoot, ".r", row.directoryName, "receipt.json"), "utf8")) as BrowserReceiptV1;
    const owner = componentModuleOwnerV1(row.cratePath);
    if (marker.version !== 1 || marker.owner !== owner || !Array.isArray(marker.files) || marker.files.some((file: unknown) => typeof file !== "string" || !file || file.startsWith("/") || file.includes("\\") || file.includes(":") || file.split("/").some((part: string) => !part || part === "." || part === ".."))) throw Error(`${row.pluginId}: invalid browser artifact ownership`);
    const files = new Map<string, string>(marker.files.map((file: string) => [file, join(directory, file)]));
    const identity = { ...browser.identity, owner, plugin: row.pluginId, package: row.packageName, profile: "release" as const, sourceCutDigest };
    if (files.size !== marker.files.length || !await verifyBrowserReceiptV1(files, browser, identity, signal)) throw Error(`${row.pluginId}: browser receipt does not bind this source cut`);
    requireNormsDescriptorBindingV1(receipt.inputs, posix.join(row.cratePath, "../..", "🔣️.json"), browser);
    browserFiles.push([row.directoryName, browser.files.map(file => [file.path, file.bytes, file.sha256])]);
  }
  if (!current()) throw Error("Norms catalog changed during verification");
  browserFiles.sort(([a], [b]) => Buffer.compare(Buffer.from(a), Buffer.from(b)));
  const browserOutputsDigest = createHash("sha256").update(JSON.stringify([sourceCutDigest, browserFiles])).digest("hex");
  return { projection, sourceCutDigest, catalogOutputsDigest: receipt.outputs, browserOutputsDigest };
}
