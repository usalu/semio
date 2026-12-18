import { realpathSync } from "node:fs";
import { isAbsolute, relative, resolve, sep } from "node:path";
import policy from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/🚪️gateway/🧬️schema/🔣️.json" with { type: "json" };
import { validateJsonSchemaSubset } from "../../../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";

const { prefix, maximumBytes } = policy.definitions.ServingPublication.const;

export function readServingPublication(line) {
  if (!line.startsWith(prefix) || Buffer.byteLength(line) > maximumBytes) return;
  const body = line.slice(prefix.length);
  let value;
  try { value = JSON.parse(body); } catch { return; }
  if (validateJsonSchemaSubset(policy.definitions.ServingPublicationRecord, value).length) return;
  const { version, digest, bytes, nativePid, catalog } = value;
  if (catalog && (!isAbsolute(catalog.catalogRoot) || resolve(catalog.catalogRoot) !== catalog.catalogRoot)) return;
  const receipt = { version, digest, bytes, ...(nativePid === undefined ? {} : { nativePid }), ...(catalog ? { catalog: { sourceDigest: catalog.sourceDigest, catalogRoot: catalog.catalogRoot } } : {}) };
  if (JSON.stringify(receipt) === body) return receipt;
}

export function readNativeDiscovery(line) {
  const shape = policy.definitions.NativeDiscovery;
  if (!line.startsWith(shape.const.prefix) || Buffer.byteLength(line) > shape.const.maximumBytes) return;
  let proof;
  try { proof = JSON.parse(line.slice(shape.const.prefix.length)); } catch { return; }
  if (validateJsonSchemaSubset(policy.definitions.NativeDiscoveryRecord, proof).length) return;
  if (isAbsolute(proof.sourceRoot) && isAbsolute(proof.catalogRoot)) return proof;
}

export function nativeDiscoveryEvidence(serving, candidates, configuredRoot, workspace, ownerCount) {
  const same = candidates.filter(proof => proof.pid === serving?.nativePid);
  if (!serving?.catalog || same.length !== 1) throw Error("Expected one native discovery record from the serving executable");
  const proof = same[0];
  const configured = relative(workspace, resolve(workspace, configuredRoot));
  if (!configured || isAbsolute(configured) || configured === ".." || configured.startsWith(".." + sep)) throw Error("Invalid native discovery checkout path");
  const servedCatalog = serving.catalog.catalogRoot;
  const source = resolve(servedCatalog, ...configured.split(sep).map(() => ".."));
  if (resolve(source, configured) !== servedCatalog || realpathSync(proof.sourceRoot) !== realpathSync(source) || realpathSync(proof.catalogRoot) !== realpathSync(servedCatalog)) {
    throw Error("The native discovery roots do not match the held serving checkout");
  }
  if (ownerCount < 1 || proof.requested !== ownerCount || proof.loaded !== ownerCount || proof.refused !== 0) {
    throw Error("The native discovery did not load each held catalog owner");
  }
  return proof;
}

export async function resolveServingRegistryRoot(configuredRoot, workspace, receipt, requireHeld) {
  const configured = resolve(workspace, configuredRoot);
  if (!receipt?.catalog) {
    if (requireHeld) throw Error("The native server did not prove a held catalog");
    return configured;
  }
  const path = relative(workspace, configured);
  if (!path || isAbsolute(path) || path === ".." || path.startsWith(".." + sep)) throw Error("The configured catalog must be inside its workspace");
  const { catalogRoot, sourceDigest } = receipt.catalog;
  const sourceRoot = resolve(catalogRoot, ...path.split(sep).map(() => ".."));
  if (sourceRoot === resolve(workspace) || resolve(sourceRoot, path) !== catalogRoot) throw Error("The serving catalog must preserve the configured checkout path");
  const { requireCheckoutSnapshotRootV1 } = await import("../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts");
  const snapshot = await requireCheckoutSnapshotRootV1(sourceRoot, resolve(workspace));
  if (snapshot.digest !== sourceDigest) throw Error("The serving catalog must match the held checkout digest");
  return catalogRoot;
}
