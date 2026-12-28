import { createHash } from "node:crypto";
import { encodePackValue } from "@semio-tech/framework-os";
import { encodeComponentReceiptV1 } from "../../../../🖨️describe/🏷️component-receipt/🧬️schema/🟦️.ts";
import type { ExtensionPackageManifestRecord } from "../../🟦️.ts";
import archive from "./📦️archive.json" with {type:"json"};

/** 🧪️ Builds a canonical descriptor pair and bound compiler receipt for an authored extension fixture. */
export function extensionPackageFixtureV1(options: Readonly<{manifest?: ExtensionPackageManifestRecord; tags?: readonly string[]; componentWasm?: Uint8Array; assets?: ReadonlyMap<string, Uint8Array>}> = {}) {
  const manifest: ExtensionPackageManifestRecord = options.manifest ?? structuredClone(archive.manifest);
  const componentWasm = options.componentWasm?.slice() ?? Uint8Array.from(Buffer.from(archive.wasmHex, "hex"));
  const value = { ...structuredClone(archive.descriptor), packageId: "semio:" + manifest.extensionId, manifest: { ...structuredClone(archive.descriptor.manifest), pluginId: manifest.extensionId, version: manifest.version, label: manifest.label, dependencies: manifest.dependencies, capabilities: manifest.capabilities, topicContributions: manifest.topicContributions, contributions: manifest.contributions, tags: options.tags ? [...options.tags] : [...archive.descriptor.manifest.tags] } };
  const descriptor = new TextEncoder().encode(JSON.stringify(value));
  const descriptorPack = encodePackValue(value);
  const sha256 = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
  const receipt = new TextEncoder().encode(encodeComponentReceiptV1({ schema: "semio.plugin.component-receipt/v1", pluginId: manifest.extensionId, packageId: value.packageId, profile: "prototype", target: "wasm32-wasip2", wasmSha256: sha256(componentWasm), wasmBytes: componentWasm.length, semanticDescriptorSha256: sha256(descriptorPack), toolchain: "rustc 1.99.0-nightly (9f36de775bc636c8e88c31a173c2bcb6995956a0)", sourceTreeDigest: "a".repeat(64), provenanceSha256: "b".repeat(64) }));
  return { manifest, descriptor, componentWasm, evidence: { descriptorPack, receipt }, ...(options.assets ? { assets: options.assets } : {}) };
}
