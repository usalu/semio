import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { artifactFiles } from "../../../../🔌️plugin/🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts";
import { MODULE_PLUGIN_ROUTE } from "../../../../🔌️plugin/📇️registry/📦️deployment/🟦️.ts";
import { PREVIEW2_VENDOR_RELATIVE, rewritePreview2ShimImportSource } from "../../../../🔌️plugin/🌐️browser-bundle/🕸️imports/🟦️.ts";

/** 🪪️ Verifies an installed extension against the receipt of its publication owner. */
export function matchesInstalledExtensionV1(value: unknown, expected: { readonly pluginId: string; readonly directoryName: string; readonly moduleUrl: string; readonly artifactSha256: string; readonly rebuiltAt: number }, bridge: boolean): boolean {
  const row = value as { extensionId?: unknown; directoryName?: unknown; moduleUrl?: unknown; packageHash?: unknown; installedAt?: unknown } | null;
  return bridge && row !== null && typeof row === "object" && row.extensionId === expected.pluginId && row.directoryName === expected.directoryName && row.moduleUrl === expected.moduleUrl && row.packageHash === expected.artifactSha256 && row.installedAt === expected.rebuiltAt;
}

/** 📦️ Compares every bounded source artifact with its canonical installed transformation. */
export async function installedExtensionBytesMatchV1(source: string, installed: string, signal?: AbortSignal): Promise<boolean> {
  signal?.throwIfAborted();
  const files = artifactFiles(source);
  try {
    for (const [name, path] of files) {
      if (name === ".semio-artifact.json") continue;
      signal?.throwIfAborted();
      const expected = createHash("sha256"), actual = createHash("sha256");
      if (name.endsWith(".js")) expected.update(rewritePreview2ShimImportSource(await readFile(path, { encoding: "utf8", signal }), `../..${MODULE_PLUGIN_ROUTE}/${PREVIEW2_VENDOR_RELATIVE}/`));
      else for await (const chunk of createReadStream(path, { signal })) expected.update(chunk);
      for await (const chunk of createReadStream(join(installed, name), { signal })) actual.update(chunk);
      if (expected.digest("hex") !== actual.digest("hex")) return false;
    }
    return true;
  } catch (error) { signal?.throwIfAborted(); if ((error as NodeJS.ErrnoException).code === "ENOENT") return false; throw error; }
}

/** 🧵️ Serializes publication and receipt replacement for one serving owner. */
export function createSerialPublicationV1() {
  let tail: Promise<void> = Promise.resolve();
  return (signal: AbortSignal, work: () => Promise<void>): Promise<void> => {
    const next = tail.then(() => { signal.throwIfAborted(); return work(); });
    tail = next.catch(() => {});
    return next;
  };
}
