import { lstatSync } from "node:fs";
import { join } from "node:path";
import { artifactFiles } from "../../../../🔌️plugin/🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts";
import { PREVIEW2_VENDOR_RELATIVE } from "../../../../🔌️plugin/🌐️browser-bundle/🕸️imports/🟦️.ts";
import { MODULE_SHARD_DIRECTORY } from "../../../../🔌️plugin/📇️registry/📦️deployment/🟦️.ts";
import { FONT_ASSET } from "../../../../../../../🔨️modules/🖼️canvas/🔤️fonts/🟦️.ts";
import { activationArtifactDigestV1, activationComponentDigestV1, activationFilesDigest } from "../../🔖️identity/🟦️.ts";
import { readActivationReceipt, type ActivationReceipt } from "../../🟦️.ts";
import type { ServeInstanceLayoutV1 } from "../🟦️.ts";

export type PreparedServeInstanceInputV1 = Readonly<{
  sourceModuleRoot: string;
  sourceExtensionsRoot: string;
  sourceReceipt: ActivationReceipt;
  directoryName: (pluginId: string) => string;
  fontAsset: string;
  signal?: AbortSignal;
}>;

type Instance = Pick<ServeInstanceLayoutV1, "variant" | "profile" | "modules" | "activation" | "extensions">;

/** ✅️ Compares an installed instance with the exact catalog roster and prepared artifact receipt. */
export async function verifyPreparedServeInstanceV1(
  layout: Instance,
  input: PreparedServeInstanceInputV1,
  expected: Readonly<{ variant: string; profile: Instance["profile"]; pluginIds: ReadonlySet<string>; extensions: "required" | "none" }>,
): Promise<void> {
  const { signal, sourceReceipt } = input;
  const instance = readActivationReceipt(layout.activation);
  const exact = (receipt: ActivationReceipt) =>
    receipt.variant === expected.variant &&
    receipt.profile === expected.profile &&
    receipt.plugins.length === expected.pluginIds.size &&
    new Set(receipt.plugins.map(row => row.pluginId)).size === expected.pluginIds.size &&
    receipt.plugins.every(row => expected.pluginIds.has(row.pluginId));
  if (layout.variant !== expected.variant || layout.profile !== expected.profile || !expected.pluginIds.size || !exact(sourceReceipt) || !exact(instance)) {
    throw Error("Exact prepared serve instance roster required");
  }

  const sourceSupport = new Map([[FONT_ASSET, input.fontAsset]]);
  const instanceSupport = new Map([[FONT_ASSET, input.fontAsset]]);
  for (const directory of [PREVIEW2_VENDOR_RELATIVE, MODULE_SHARD_DIRECTORY]) {
    signal?.throwIfAborted();
    const from = artifactFiles(join(input.sourceModuleRoot, directory));
    const to = artifactFiles(join(layout.modules, directory));
    if (!from.size || !to.size) throw Error("Complete prepared serve support required");
    for (const [name, path] of from) sourceSupport.set(join(directory, name), path);
    for (const [name, path] of to) instanceSupport.set(join(directory, name), path);
  }
  const supportDigest = await activationFilesDigest(sourceSupport, signal);
  if (await activationFilesDigest(instanceSupport, signal) !== supportDigest) {
    throw Error("Prepared serve instance support differs");
  }

  const instanceRows = new Map(instance.plugins.map(row => [row.pluginId, row]));
  for (const prior of sourceReceipt.plugins) {
    signal?.throwIfAborted();
    const actual = instanceRows.get(prior.pluginId)!;
    const directory = input.directoryName(prior.pluginId);
    const sourceDigest = await activationComponentDigestV1(join(input.sourceModuleRoot, directory), signal);
    const installedDigest = await activationComponentDigestV1(join(layout.modules, directory), signal);
    if (
      activationArtifactDigestV1(supportDigest, sourceDigest) !== prior.artifactSha256 ||
      installedDigest !== sourceDigest ||
      actual.artifactSha256 !== sourceDigest ||
      actual.sourceContentSha256 !== prior.sourceContentSha256
    ) {
      throw Error("Prepared serve instance component differs: " + prior.pluginId);
    }
  }

  if (expected.extensions === "none") {
    for (const root of [input.sourceExtensionsRoot, layout.extensions]) {
      if (lstatSync(root, { throwIfNoEntry: false }) && artifactFiles(root).size) throw Error("Prepared serve instance cannot contain extensions");
    }
  } else {
    const original = artifactFiles(input.sourceExtensionsRoot);
    const installed = artifactFiles(layout.extensions);
    if (!original.size || !installed.size || await activationFilesDigest(original, signal) !== await activationFilesDigest(installed, signal)) {
      throw Error("Prepared serve instance extensions differ");
    }
  }
  signal?.throwIfAborted();
}
