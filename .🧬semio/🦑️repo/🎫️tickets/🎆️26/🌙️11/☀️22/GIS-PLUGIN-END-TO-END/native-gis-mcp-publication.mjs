import { readFileSync, statSync } from "node:fs";
import { join, resolve } from "node:path";
import { publishedCargoArtifactDirectoryV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📤️published/🟦️.ts";
import { fileURLToPath } from "node:url";
import { cargoBinarySourcesFreshnessV1, parseCargoBinarySourcesV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🟦️.ts";

export async function nativeGisPublicationBacking(backing, { workspace = process.cwd(), platform = process.platform, findDarwinPlacement } = {}) {
  if (platform !== "darwin") return backing;
  const find = findDarwinPlacement ?? (await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/📍️layout/⚓️active.ts")).repositoryAdoptableDarwinCompilerPlacementV1;
  return (await find(workspace))?.root ?? backing;
}

export function nativeGisPublicationPaths(backing, manifest, platform = process.platform) {
  const directory = publishedCargoArtifactDirectoryV1(resolve(backing), resolve(manifest), "prototype");
  return { binary: join(directory, platform === "win32" ? "semio-os-mcp.exe" : "semio-os-mcp"), receipt: join(directory, "semio-os-mcp.sources.json") };
}

export function observeNativeGisPublication(binary, receiptPath, required) {
  const stat = path => statSync(path, { throwIfNoEntry: false });
  if (!stat(binary)?.isFile() || !stat(receiptPath)?.isFile()) return null;
  const receipt = parseCargoBinarySourcesV1(readFileSync(receiptPath, "utf8"));
  if (!receipt) return null;
  const recorded = new Set(receipt.sources.map(source => resolve(source)));
  if (!required.every(source => recorded.has(resolve(source)))) return null;
  if (!cargoBinarySourcesFreshnessV1(receipt, path => stat(path)?.mtimeMs ?? null).fresh) return null;
  return { kind: "current-mcp-publication", builtAtMs: receipt.builtAtMs };
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const [backing, manifest, ...required] = process.argv.slice(2);
  const root = await nativeGisPublicationBacking(backing);
  const { binary, receipt } = nativeGisPublicationPaths(root, manifest);
  const publication = observeNativeGisPublication(binary, receipt, required);
  if (publication) console.log(JSON.stringify({ ...publication, receipt }));
}
