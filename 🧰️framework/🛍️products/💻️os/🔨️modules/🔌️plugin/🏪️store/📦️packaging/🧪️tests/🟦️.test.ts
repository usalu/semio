import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { unzipSync } from "fflate";
import Ajv from "ajv";
import { loadProductFunctionsV1 } from "@semio-tech/process/testing/extracted-function";
import { encodePackValue } from "@semio-tech/framework-os";
import { COMPONENT_RECEIPT_SCHEMA_ID, encodeComponentReceiptV1 } from "@semio-tech/framework-plugin/describe/component-receipt";
import { packExtensionPackage, unpackExtensionPackage } from "../../📥️installation/🟦️.ts";
import schema from "../🧬️schema/🏷️manifest/🔣️.json" with { type: "json" };
import fixture from "./🔣️projection.json" with { type: "json" };
import channel from "../../../../🧑‍💻dev/🔖️channel-version/📌️pin/🔣️.json" with { type: "json" };

const digest = (value: Uint8Array) => createHash("sha256").update(value).digest("hex");
test("the actual producer packages the held descriptor, pins and compiler evidence", async () => {
  const label = { native: { en: "Fixture", de: "Fixture" }, reuse: { en: "Fixture", de: "Fixture" } };
  const descriptor = { descriptorVersion: 1, packageId: fixture.packageId, role: "extension", manifest: { pluginId: fixture.pluginId, label, version: fixture.version, apps: [], examples: [], capabilities: fixture.capabilities, dependencies: fixture.dependencies, topicContributions: fixture.topicContributions, contributions: fixture.contributions }, execution: "isolated", executionProtocol: { appChannelVersion: channel.channelVersion }, quotas: {}, contributions: {} };
  const json = Buffer.from(JSON.stringify(descriptor)), pack = encodePackValue(descriptor), wasm = Buffer.from([0, 97, 115, 109, 1, 0, 0, 0]);
  const receipt = Buffer.from(encodeComponentReceiptV1({ schema: COMPONENT_RECEIPT_SCHEMA_ID, pluginId: fixture.pluginId, packageId: fixture.packageId, profile: "release", target: "wasm32-wasip2", wasmSha256: digest(wasm), wasmBytes: wasm.length, semanticDescriptorSha256: digest(pack), toolchain: "rustc 1.99.0-nightly (9f36de775bc636c8e88c31a173c2bcb6995956a0)", sourceTreeDigest: "3".repeat(64), provenanceSha256: "4".repeat(64) }));
  const phase = { signal: new AbortController().signal }, input = new Map([["component", wasm], ["descriptor", json], ["pack", pack], ["receipt", receipt]]);
  let rechecked = false;
  const model = { component: "component", descriptor: "descriptor", descriptorPack: "pack", receiptPath: "receipt", pair: { role: "extension", extends: fixture.host, version: fixture.version, descriptor }, control: phase, recheck: async () => { rechecked = true; } };
  let written: Uint8Array | undefined;
  const invoke = async (...args: any[]) => args.at(-1)({ root: "/products", control: phase, directory: "/scratch" }, phase);
  const ports = {
    requireIssuedResourceControlInvocationV1: () => {}, readNativeCallerAuthorityV1: () => ({ original: { buildMode: "release" } }), sameCallerCheckoutV1: () => true,
    componentStageTargetV1: () => ({ role: "extension", pluginId: fixture.pluginId, cratePath: "fixture", directoryName: fixture.directoryName, extends: fixture.host }),
    buildComponentClosureV1: async () => {}, repositoryCargoNetworkV1: () => ({}), withComponentModelV1: async (...args: any[]) => args.at(-1)(model),
    readArtifactBytesV1: async (path: string) => new Uint8Array(input.get(path)!), packExtensionPackage,
    withRepositoryCacheStoreV1: invoke, withArtifactScratchV1: invoke, withArtifactDestinationTaskV1: invoke, withRepositoryArtifactDestinationV1: invoke,
    stageRepositoryArtifacts: async () => { expect(rechecked).toBe(true); }, extensionPackageRequestV1: () => ({ path: "/published", owner: "fixture" }),
    writeFile: async (_path: string, value: Uint8Array) => { written = value.slice(); },
  };
  const { runExtensionComponentPackage } = await loadProductFunctionsV1(new URL("../🟦️.ts", import.meta.url), ["runExtensionComponentPackage"], ports);
  await runExtensionComponentPackage({ invocation: { capabilities: {} }, control: phase, componentDir: "/component", repoRoot: "/workspace" });
  expect(written).toBeDefined();
  const unpacked = unpackExtensionPackage(written!);
  expect(unpacked.manifest.dependencies).toEqual(fixture.dependencies);
  expect(unpacked.manifest.topicContributions).toEqual(fixture.topicContributions);
  expect(unpacked.manifest.contributions).toEqual(fixture.contributions);
  expect(unpacked.descriptorBytes).toEqual(new Uint8Array(json));
  expect(unpacked.evidence.descriptorPack).toEqual(pack);
  expect(unpacked.evidence.receipt).toEqual(new Uint8Array(receipt));
  const validator = new Ajv({ strict: false }); validator.addSchema({ $id: "semio:locale/localized-label", type: "object" });
  const manifest = { ...unpacked.manifest, packageFormat: 1 };
  expect(validator.validate(schema, manifest)).toBe(true);
  expect(validator.validate(schema, { ...manifest, dependencies: [] })).toBe(false);
  expect(() => packExtensionPackage({ manifest, descriptor: json, componentWasm: Buffer.from([0, 97, 115, 109, 2, 0, 0, 0]), evidence: { descriptorPack: pack, receipt } })).toThrow("does not bind");
  expect(() => packExtensionPackage({ manifest: { ...manifest, dependencies: [{ pluginId: fixture.host, version: "^1.2.3" }] }, descriptor: json, componentWasm: wasm, evidence: { descriptorPack: pack, receipt } })).toThrow("exact dependency pin");
  const offset = 12 + new DataView(written!.buffer, written!.byteOffset + 8, 4).getUint32(0, true);
  const zip = unzipSync(written!.subarray(offset));
  expect(zip["component.wasm"]).toEqual(new Uint8Array(wasm));
  expect(zip["🔣️.json"]).toEqual(new Uint8Array(json));
});
