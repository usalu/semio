import { createReadStream, statSync } from "node:fs";
import { createHash } from "node:crypto";
import { join } from "node:path";
import { MODULE_BRIDGE_FILE } from "@semio-tech/plugin-registry/deployment";
import { MODULE_SHARD_DIRECTORY } from "../../../🔌️plugin/📇️registry/📦️deployment/🟦️.ts";
import { PREVIEW2_VENDOR_RELATIVE } from "../../../🔌️plugin/🌐️browser-bundle/🕸️imports/🟦️.ts";
import { FONT_ASSET } from "../../../../../../🔨️modules/🖼️canvas/🔤️fonts/🟦️.ts";
import { writeStagedSourceFreshness } from "../../../🔌️plugin/📦️packages/🦀️rust/🏗️build/🔍️freshness/🟦️.ts";
import { artifactFiles } from "../../../🔌️plugin/📦️packages/🦀️rust/🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts";
import type { ActivationArtifact } from "../🟦️.ts";

/** 🔏️ Includes every completed module/support byte in its runtime activation identity. */
async function activationFilesDigest(files: ReadonlyMap<string, string>, signal?: AbortSignal): Promise<string> {
  const hash = createHash("sha256");
  for (const [name, path] of [...files].sort(([a], [b]) => a < b ? -1 : a > b ? 1 : 0)) {
    signal?.throwIfAborted();
    hash.update(JSON.stringify([name.replaceAll("\\", "/"), statSync(path).size]) + "\n");
    for await (const chunk of createReadStream(path, { signal })) hash.update(chunk);
  }
  return hash.digest("hex");
}

/** 📦️ Identifies the complete browser package using the standard activation file framing. */
export function activationComponentDigestV1(directory: string, signal?: AbortSignal): Promise<string> {
  signal?.throwIfAborted();
  const files = artifactFiles(directory);
  if (!files.has(MODULE_BRIDGE_FILE)) throw Error("Browser component lacks its declared bridge");
  return activationFilesDigest(files, signal);
}

/** 🧰️ Identifies the shared browser shims, shards and font pack used by an activation. */
export function activationSupportDigestV1(moduleRoot: string, fontAsset: string, signal?: AbortSignal): Promise<string> {
  const support = new Map<string, string>([[FONT_ASSET, fontAsset]]);
  for (const directory of [PREVIEW2_VENDOR_RELATIVE, MODULE_SHARD_DIRECTORY]) {
    for (const [name, path] of artifactFiles(join(moduleRoot, directory))) support.set(join(directory, name), path);
  }
  return activationFilesDigest(support, signal);
}

/** 🧾️ Compares every activated artifact with its current module and support bytes. */
export async function activationReceiptArtifactsCurrentV1(rows: readonly Readonly<{pluginId: string; artifactSha256: string}>[], supportDigest: string, componentDigest: (id: string) => Promise<string>): Promise<boolean> {
  for (const row of rows) if (activationArtifactDigestV1(supportDigest, await componentDigest(row.pluginId)) !== row.artifactSha256) return false;
  return true;
}

/** 🔗️ Combines the support and component identities used by activation receipts. */
export function activationArtifactDigestV1(supportDigest: string, componentDigest: string): string {
  return createHash("sha256").update(supportDigest + componentDigest).digest("hex");
}

/** 🧮️ Observes completed module bytes and current bounded owner sources before receipt reuse. */
export async function collectActivationArtifactsV1(components: readonly Readonly<{ pluginId: string; files: ReadonlyMap<string, string>; sourceRoot: string; freshnessDirectory: string }>[], supportDigest: string, signal: AbortSignal): Promise<readonly ActivationArtifact[]> {
  const completed: ActivationArtifact[] = [];
  for (const component of components) {
    signal.throwIfAborted();
    const digest = await activationFilesDigest(component.files, signal);
    const sourceContentSha256 = await writeStagedSourceFreshness(component.freshnessDirectory, component.sourceRoot, signal);
    completed.push({ pluginId: component.pluginId, artifactSha256: activationArtifactDigestV1(supportDigest, digest), sourceContentSha256 });
  }
  return completed;
}

export { activationFilesDigest };
