import { expect, test } from "bun:test";
import { sha256 } from "@noble/hashes/sha2.js";
import { mkdtemp, mkdir, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { APP_CHANNEL_VERSION } from "../../../../../../../🔨️modules/🧾️app-channel/🔢️request-sequence/🟦️.ts";
import { encodePackValue } from "../../../../../../../🔨️modules/🎁️packs/🟦️.ts";
import { verifySemanticDescriptorPairBytesV1 } from "../../../📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts";
import { COMPONENT_RECEIPT_SCHEMA_ID, COMPONENT_TARGET, encodeComponentReceiptV1 } from "../../../🖨️describe/🏷️component-receipt/🧬️schema/🟦️.ts";
import { HOST_GUEST_CONTRACT_RECORD_FILE, encodeHostGuestContractIdentityV1, hostGuestContractIdentityV1 } from "../../../🖨️describe/🏷️component-receipt/🤝️host-guest-contract/🟦️.ts";
import { componentSourcesV1, encodeComponentSourcesV1 } from "../../../🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts";
import { componentModelGenerationV1 } from "../../📋️contract/🟦️.ts";
import { assertComponentCheckoutProvenanceV1 } from "../../📸️provenance/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with { type: "json" };
import { readRetainedComponentModelV1 } from "../🟦️.ts";
import fixture from "./🔣️source-evidence.json" with { type: "json" };

const digest = (bytes: Uint8Array | string): string => Buffer.from(sha256(typeof bytes === "string" ? new TextEncoder().encode(bytes) : bytes)).toString("hex");

test("a retained release model exposes its verified source rows for a live checkout proof", async () => {
  const parent = await mkdtemp(join(process.env.SEMIO_TICKET_DIR ?? tmpdir(), "m-"));
  try {
    const descriptor = { ...fixture.descriptor, executionProtocol: { appChannelVersion: APP_CHANNEL_VERSION } };
    const names = schema.definitions.Protocol.const;
    const json = Buffer.from(JSON.stringify(descriptor));
    const pack = encodePackValue(descriptor);
    const pair = verifySemanticDescriptorPairBytesV1(json, pack);
    const component = Buffer.from(fixture.componentHeader, "hex");
    expect(digest(fixture.contents)).toEqual(fixture.sourceSha256);
    const sources = componentSourcesV1([[fixture.path, fixture.sourceSha256], [fixture.absent, null]]);
    const sourceBytes = Buffer.from(encodeComponentSourcesV1(sources));
    const contract = Buffer.from(encodeHostGuestContractIdentityV1(await hostGuestContractIdentityV1(process.cwd())));
    const receipt = Buffer.from(encodeComponentReceiptV1({
      schema: COMPONENT_RECEIPT_SCHEMA_ID, pluginId: pair.pluginId, packageId: pair.packageId, target: COMPONENT_TARGET,
      profile: "release", wasmSha256: digest(component), wasmBytes: component.byteLength, toolchain: fixture.toolchain,
      semanticDescriptorSha256: pair.semanticSha256, sourceTreeDigest: sources.sourceTreeDigest, provenanceSha256: digest(fixture.contents),
    }));
    const root = join(parent, componentModelGenerationV1({ receipt, sources: sourceBytes, contract }));
    await mkdir(root);
    const files = {
      [names.component]: component, [names.descriptor]: json, [names.descriptorPack]: pack,
      [names.receipt]: receipt, [names.sources]: sourceBytes, [HOST_GUEST_CONTRACT_RECORD_FILE]: contract,
    };
    await Promise.all(Object.entries(files).map(([name, bytes]) => writeFile(join(root, name), bytes)));
    const signal = new AbortController().signal;
    const control = { signal, remainingMilliseconds: () => null, publish: () => {}, yieldContinuation: async () => {} };
    const artifact = { path: root, files: Object.keys(files), control, recheck: async () => {} };
    const model = await readRetainedComponentModelV1({ version: 1, mode: "release", pluginId: pair.pluginId, cratePath: "fixtures/model" }, artifact as Parameters<typeof readRetainedComponentModelV1>[1]);
    expect(model.sources).toEqual(sources);
    const proof = { sources: model.sources.rows, sourceTreeDigest: model.sources.sourceTreeDigest };
    await writeFile(join(parent, fixture.path), fixture.contents);
    await assertComponentCheckoutProvenanceV1(parent, proof, signal, "live");
    await writeFile(join(parent, fixture.path), fixture.changed);
    await expect(assertComponentCheckoutProvenanceV1(parent, proof, signal, "live")).rejects.toThrow("Component provenance differs from checkout");
  } finally {
    await rm(parent, { recursive: true, force: true });
  }
});
