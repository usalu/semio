import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { isAbsolute, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { decodeTrustedPluginModuleBundleV1, validateTrustedPluginModuleIndexV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📦️deployment/🧬️schema/🟦️.ts";
import { trustedPluginModuleSourceOfEntryV1, verifyTrustedPluginModuleFileV1 } from "@semio-tech/framework/plugin-module";

const roots = ["stdio", "stdio-text", "gis", "sourcing", "space"];
const extensions = ["sourcing-module-beams", "sourcing-module-slabs", "sourcing-module-windows"];
const digest = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
const requireValue = (condition: unknown) => { if (!condition) throw new Error("refused"); };
const unique = (rows: any[], id: string) => { const matches = rows.filter(row => row.pluginId === id); requireValue(matches.length === 1); return matches[0]; };
const identity = (a: any, b: any) => a.pluginId === b.pluginId && a.packageId === b.packageId && a.version === b.version;

export async function verifyEvidence(record: any, generation: any, bundleBytes: Uint8Array, indexValue: unknown, get: (path: string, max: number) => Promise<Uint8Array>, strictExtensions = false) {
  requireValue(digest(bundleBytes) === record.bundle.sha256 && bundleBytes.length === record.bundle.byteLength);
  const bundle = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(bundleBytes));
  const profiles = bundle.profiles.filter((p: any) => p.id === record.profileId && p.generationId === record.generationId);
  requireValue(profiles.length === 1 && generation.profileId === record.profileId && generation.generationId === record.generationId);
  const closure = profiles[0].selectedClosure;
  const index = validateTrustedPluginModuleIndexV1(indexValue);
  requireValue(index.generationId === record.generationId && closure.length === index.modules.length && generation.packages.length === closure.length);
  for (const id of roots) unique(closure, id);
  const verifiedSourcingExtensionClaims = extensions.filter(id => closure.some((row: any) => row.pluginId === id));
  const missingSourcingExtensionClaims = extensions.filter(id => !verifiedSourcingExtensionClaims.includes(id));
  requireValue(!strictExtensions || missingSourcingExtensionClaims.length === 0);
  for (const entry of index.modules) {
    const selected = unique(closure, entry.pluginId), pkg = unique(bundle.packages, entry.pluginId), producer = unique(generation.packages, entry.pluginId);
    requireValue(identity(selected, pkg) && identity(selected, entry) && producer.packageId === entry.packageId);
    requireValue(pkg.component.sha256 === producer.component.sha256 && pkg.component.byteLength === producer.component.byteLength && pkg.descriptor.sha256 === producer.descriptor.sha256 && pkg.descriptor.byteLength === producer.descriptor.byteLength);
    requireValue(entry.componentSha256 === pkg.component.sha256 && entry.descriptorByteSha256 === pkg.descriptor.sha256 && entry.bundleSha256 === pkg.pluginModule.sha256 && entry.bundleByteLength === pkg.pluginModule.byteLength);
    if (extensions.includes(entry.pluginId)) requireValue(pkg.role === "extension" && entry.extendsPluginId === "sourcing");
    const base = "/trusted-catalog/plugin-modules/" + entry.bundleSha256;
    const bytes = await get(base, entry.bundleByteLength);
    requireValue(bytes.length === entry.bundleByteLength && digest(bytes) === entry.bundleSha256);
    const manifest = decodeTrustedPluginModuleBundleV1(bytes, trustedPluginModuleSourceOfEntryV1(entry));
    requireValue(manifest.entry === entry.entry);
    for (const file of manifest.files) {
      const body = await get(base + "/" + file.path.split("/").map(encodeURIComponent).join("/"), file.byteLength);
      requireValue(await verifyTrustedPluginModuleFileV1(file, body));
    }
  }
  return { schema: "semio.sourcing.hub-acceptance/v1", ok: true, generationId: record.generationId, selectedRoots: roots, verifiedSourcingExtensionClaims, missingSourcingExtensionClaims, verifiedModules: index.modules.length, authentication: "separate-browser-acceptance", signature: "not-verified" };
}

async function main() {
  const root = process.env.S_PRESENCE_HUB_DATA;
  requireValue(typeof root === "string" && isAbsolute(root));
  requireValue(process.argv.length === 2 || (process.argv.length === 3 && process.argv[2] === "--strict-extensions"));
  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(), 120_000);
  try {
    const get = async (path: string, max: number) => {
      const response = await fetch("http://127.0.0.1:8789" + path, { signal: controller.signal, redirect: "error" });
      requireValue(response.status === 200 && Number(response.headers.get("content-length") ?? 0) <= max);
      const reader = response.body!.getReader(), parts: Uint8Array[] = []; let size = 0;
      for (;;) { const { done, value } = await reader.read(); if (done) break; size += value.length; if (size > max) { await reader.cancel(); throw new Error("refused"); } parts.push(value); }
      return Buffer.concat(parts, size);
    };
    for (const path of ["/healthz", "/readyz"]) { const response = await fetch("http://127.0.0.1:8789" + path, { signal: controller.signal, redirect: "error" }); requireValue(response.status === 200); await response.body?.cancel(); }
    const provenance = await import(resolve("🌎️hub/🏗️bootstrap/🧾️provenance/🟦️.ts"));
    const start = Date.now(), control = { maxBytes: 128 * 1024 * 1024, maxWork: 65536, chunkBytes: 1024 * 1024, cancelled: () => controller.signal.aborted, remainingMs: () => Math.max(0, 120000 - (Date.now() - start)), onProgress: () => {} };
    const first = await provenance.readTrustedCatalogPublicationProvenanceV1(root!, control);
    requireValue(first.record.profileId === "local-stdio-stdio-text-gis-sourcing-space-open-v1");
    const bytes = await readFile(first.record.bundle.path);
    const index = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(await get("/trusted-catalog/plugin-modules", 4 * 1024 * 1024)));
    const result = await verifyEvidence(first.record, first.generation, bytes, index, get, process.argv[2] === "--strict-extensions");
    const last = await provenance.readTrustedCatalogPublicationProvenanceV1(root!, control);
    requireValue(first.record.pointer.sha256 === last.record.pointer.sha256);
    console.log(JSON.stringify(result));
  } finally { clearTimeout(timer); }
}

if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) main().catch(() => { console.log(JSON.stringify({ schema: "semio.sourcing.hub-acceptance/v1", ok: false, error: "verification-refused" })); process.exitCode = 1; });
