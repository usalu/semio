/** 🔏️ Verifies the immutable release model published by the CAD component owner. */
import { createHash } from "node:crypto";
import { constants, lstatSync, readFileSync, realpathSync } from "node:fs";
import { open } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { checkoutSnapshotOfV1, requireCheckoutSnapshotRootV1 } from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import nativeSchema from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧬️schema/🔣️.json" with { type: "json" };
import { repositoryCachePartitionRootDataV1 } from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts";
import { verifySemanticDescriptorPairBytesV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts";
import { actorPreparationPolicyV1, readActorPreparationV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/🌱️actor-preparation/🟦️.ts";
import { componentModelGenerationPathV1, componentModelGenerationV1, componentModelLayoutV1, readComponentModelHeadV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/📋️contract/🟦️.ts";
import modelSchema from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/🧬️schema/🔣️.json" with { type: "json" };
import { assertComponentCheckoutProvenanceV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/📸️provenance/🟦️.ts";
import { COMPONENT_RECEIPT_MAX_BYTES, COMPONENT_TARGET, parseComponentReceiptV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🧬️schema/🟦️.ts";
import { HOST_GUEST_CONTRACT_RECORD_FILE, HOST_GUEST_CONTRACT_RECORD_MAX_BYTES, parseHostGuestContractIdentityV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🤝️host-guest-contract/🟦️.ts";
import { parseComponentSourcesV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts";
import components from "./cad-release-components.json" with { type: "json" };

const digestPattern = /^[0-9a-f]{64}$/u;
const names = modelSchema.definitions.Protocol.const;
const componentHeader = Buffer.from(nativeSchema.definitions.Policy.const.componentHeader);
const text = new TextDecoder("utf-8", { fatal: true });
const sha256 = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");

function physical(path: string) {
  const stat = lstatSync(path, { bigint: true, throwIfNoEntry: false });
  if (stat && (stat.isSymbolicLink() || realpathSync(path) !== path)) throw Error(`Physical canonical path required: ${path}`);
  return stat;
}

function readBounded(path: string, maximumBytes: number) {
  const stat = physical(path);
  if (!stat?.isFile() || stat.size === 0n || stat.size > BigInt(maximumBytes)) throw Error(`Bounded physical file required: ${path}`);
  const bytes = readFileSync(path, { flag: constants.O_RDONLY | (constants.O_NOFOLLOW ?? 0) });
  if (BigInt(bytes.length) !== stat.size) throw Error(`Model metadata changed: ${path}`);
  return bytes;
}

async function observeArtifact(path: string, expectedBytes: number) {
  const before = physical(path);
  if (!before?.isFile() || before.size !== BigInt(expectedBytes)) throw Error("Raw component size mismatch");
  const file = await open(path, constants.O_RDONLY | (constants.O_NOFOLLOW ?? 0));
  const keys = ["dev", "ino", "size", "mtimeNs", "ctimeNs"] as const;
  const same = (stat: typeof before | undefined) => stat && keys.every(key => stat[key] === before[key]);
  try {
    if (!same(await file.stat({ bigint: true }))) throw Error("Raw component inode changed");
    const header = Buffer.alloc(componentHeader.length);
    const prefix = await file.read(header, 0, header.length, 0);
    if (prefix.bytesRead !== header.length || !header.equals(componentHeader)) throw Error("Raw artifact is not a WebAssembly component");
    const hash = createHash("sha256");
    for await (const chunk of file.createReadStream({ start: 0, autoClose: false })) hash.update(chunk);
    if (!same(await file.stat({ bigint: true })) || !same(physical(path))) throw Error("Raw component changed");
    return hash.digest("hex");
  } finally {
    await file.close();
  }
}

/** 🔒️ Resolves the release lock path owned by a CAD component. */
export function cadNativeLockPathV1(componentId: keyof typeof components) {
  const { owner } = components[componentId];
  return componentId === "cad" ? "🌎️hub/Cargo.lock" : owner.slice(0, owner.lastIndexOf("/")) + "/Cargo.lock";
}

/** 🧬️ Binds the active model generation and raw bytes to an issued checkout and pinned Cargo lock. */
export async function verifyCadPublishedModelV1(workspace: string, componentId: string, snapshotPath: string, snapshotSha256: string, lockSha256: string, expectedGeneration?: string, includeEvidence = false, exportedModelRoot?: string) {
  if (!Object.hasOwn(components, componentId) || !digestPattern.test(snapshotSha256) || !digestPattern.test(lockSha256)) throw Error("Known component, checkout SHA-256 and lock SHA-256 required");
  const root = resolve(workspace), cut = resolve(root, snapshotPath);
  if (!physical(cut)?.isDirectory() || !checkoutSnapshotOfV1(cut, root)
    || (await requireCheckoutSnapshotRootV1(cut, root)).digest !== snapshotSha256) throw Error("Managed checkout digest mismatch");

  const component = components[componentId as keyof typeof components];
  const cratePath = component.owner + "/📦️packages/🦀️rust";
  const manifestPath = cratePath + "/Cargo.toml";
  const lockPath = cadNativeLockPathV1(componentId as keyof typeof components);
  const products = repositoryCachePartitionRootDataV1(root, "products");
  const stored = componentModelLayoutV1(products, { version: 1, mode: "release", pluginId: componentId, cratePath });
  const exported = exportedModelRoot === undefined ? undefined : resolve(root, exportedModelRoot);
  if (exported && (!physical(exported)?.isDirectory() || realpathSync(exported) !== exported)) throw Error("Physical exported model directory required");
  const layout = exported ? { ...stored, directory: exported, head: join(exported, "head.json") } : stored;
  const headBytes = readBounded(layout.head, modelSchema.definitions.Layout.const.maximumHeadBytes);
  const { generation, previous } = readComponentModelHeadV1(JSON.parse(text.decode(headBytes)));
  if (exported && previous.length) throw Error("Exported model head must select only the exported generation");
  if (expectedGeneration !== undefined && generation !== expectedGeneration) throw Error("Model head does not select the expected generation");
  const directory = componentModelGenerationPathV1(layout, generation);
  if (!physical(directory)?.isDirectory()) throw Error("Selected immutable model generation is missing");

  const receiptPath = join(directory, names.receipt);
  const receiptBytes = readBounded(receiptPath, COMPONENT_RECEIPT_MAX_BYTES);
  const receipt = parseComponentReceiptV1(text.decode(receiptBytes));
  if (receipt.pluginId !== componentId || receipt.packageId !== component.packageId || receipt.profile !== "release"
    || receipt.target !== COMPONENT_TARGET) throw Error("Model receipt identity is not the selected WASI release");
  const descriptor = readBounded(join(directory, names.descriptor), 8 * 1024 ** 2);
  const pack = readBounded(join(directory, names.descriptorPack), 8 * 1024 ** 2);
  const pair = verifySemanticDescriptorPairBytesV1(descriptor, pack);
  if (pair.pluginId !== componentId || pair.packageId !== component.packageId
    || pair.semanticSha256 !== receipt.semanticDescriptorSha256) throw Error("Model descriptor identity does not match the receipt");

  const sourcesBytes = readBounded(join(directory, names.sources), 32 * 1024 ** 2);
  const sources = parseComponentSourcesV1(text.decode(sourcesBytes));
  if (sources.sourceTreeDigest !== receipt.sourceTreeDigest) throw Error("Model source evidence does not match the receipt");
  const contractBytes = readBounded(join(directory, HOST_GUEST_CONTRACT_RECORD_FILE), HOST_GUEST_CONTRACT_RECORD_MAX_BYTES);
  if (!parseHostGuestContractIdentityV1(text.decode(contractBytes))) throw Error("Canonical model host-guest contract required");

  const lock = join(cut, lockPath), manifest = join(cut, manifestPath);
  const manifestBytes = readBounded(manifest, 1024 ** 2);
  const cargo = Bun.TOML.parse(text.decode(manifestBytes)) as { package?: { name?: string; workspace?: string } };
  const expectedWorkspace = resolve(cut, lockPath, "..");
  const rows = new Map(sources.rows);
  if (cargo.package?.name !== component.package || !cargo.package.workspace
    || resolve(manifest, "..", cargo.package.workspace) !== expectedWorkspace
    || rows.get(manifestPath) !== sha256(manifestBytes) || rows.get(lockPath) !== lockSha256
    || sha256(readBounded(lock, 16 * 1024 ** 2)) !== lockSha256) throw Error("Model, snapshot workspace and pinned Cargo lock disagree");
  await assertComponentCheckoutProvenanceV1(cut, { sourceTreeDigest: sources.sourceTreeDigest, sources: sources.rows });

  const artifact = join(directory, names.component);
  const artifactSha256 = await observeArtifact(artifact, receipt.wasmBytes);
  if (artifactSha256 !== receipt.wasmSha256) throw Error("Raw component SHA-256 mismatch");
  const actor = join(directory, actorPreparationPolicyV1.image);
  const actorReceipt = join(directory, actorPreparationPolicyV1.receipt);
  const preparation = physical(actor) || physical(actorReceipt)
    ? await readActorPreparationV1(actor, actorReceipt, artifactSha256, new AbortController().signal) : undefined;
  if (generation !== componentModelGenerationV1({ receipt: receiptBytes, sources: sourcesBytes, contract: contractBytes,
    ...(preparation ? { actorImageSha256: preparation.imageSha256 } : {}) })) throw Error("Model generation digest mismatch");
  if (!headBytes.equals(readBounded(layout.head, modelSchema.definitions.Layout.const.maximumHeadBytes))) throw Error("Model head changed during verification");
  if ((await requireCheckoutSnapshotRootV1(cut, root)).digest !== snapshotSha256) throw Error("Managed checkout changed during verification");
  return { componentId, generation, artifact, sha256: artifactSha256, bytes: receipt.wasmBytes, receipt: receiptPath, receiptSha256: sha256(receiptBytes),
    sourceTreeDigest: receipt.sourceTreeDigest, provenanceSha256: receipt.provenanceSha256, snapshot: cut, snapshotSha256, lock, lockSha256, manifest,
    ...(includeEvidence ? { evidence: { receipt: receiptBytes, sources: sourcesBytes, descriptor, pack },
      recheckHead: () => { if (!headBytes.equals(readBounded(layout.head, modelSchema.definitions.Layout.const.maximumHeadBytes))) throw Error("Model head changed during adoption"); } } : {}) };
}

if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) {
  const [componentId, snapshot, snapshotSha256, lockSha256, ...options] = process.argv.slice(2);
  const exportFlag = "--exported-model=";
  const exported = options.at(-1)?.startsWith(exportFlag) ? options.pop()!.slice(exportFlag.length) : undefined;
  if (!componentId || !snapshot || !snapshotSha256 || !lockSha256 || options.length > 1 || exported === "") throw Error("Usage: verify-cad-published-model.ts <component-id> <snapshot-root> <snapshot-sha> <locked-sha> [expected-generation] [--exported-model=<directory>]");
  console.log(JSON.stringify(await verifyCadPublishedModelV1(process.cwd(), componentId, snapshot, snapshotSha256, lockSha256, options[0], false, exported)));
}
