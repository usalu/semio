import { createHash } from "node:crypto";
import { join } from "node:path";
import { FONT_ASSET } from "../../../../../../../🔨️modules/🖼️canvas/📦️packages/🟦️typescript/🔤️fonts/🟦️.ts";
import { artifactFiles } from "../../../../🔌️plugin/🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts";
import { PREVIEW2_VENDOR_RELATIVE } from "../../../../🔌️plugin/🌐️browser-bundle/🕸️imports/🟦️.ts";
import { MODULE_SHARD_DIRECTORY } from "../../../../🔌️plugin/📇️registry/📦️deployment/🟦️.ts";
import { activationFilesDigest } from "../../../♻️activation/🔖️identity/🟦️.ts";

/** 🔏️ Reproduces the canonical support-qualified activation identity for a shared module. */
export async function qualifiedSharedDigestV1(moduleRoot: string, fontPath: string, packageDigest: string): Promise<string> {
  const support = new Map<string, string>();
  for (const base of [PREVIEW2_VENDOR_RELATIVE, MODULE_SHARD_DIRECTORY]) for (const [name, path] of artifactFiles(join(moduleRoot, base))) support.set(join(base, name), path);
  support.set(FONT_ASSET, fontPath);
  return createHash("sha256").update(await activationFilesDigest(support) + packageDigest).digest("hex");
}
