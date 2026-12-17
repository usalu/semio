import { readFile, realpath } from "node:fs/promises";
import { join } from "node:path";
import { snapshotPlanRootsV1, snapshotReadHeldV1 } from "../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/📌️read/🟦️.ts";
import { COMPONENT_SOURCES_FILE, parseComponentSourcesV1 } from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts";
import { assertComponentCheckoutProvenanceV1 } from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/📸️provenance/🟦️.ts";

import { cargoProvenanceRowsDigestV1 } from "../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts";

/** 🧾️ Source identity from one verified, held component. */
export type PublishedComponentSourceBindingV1 = Readonly<{ id: string; directory: string; sourceTreeDigest: string }>;

/** ✂️ The union of the held components' agreed source observations. */
export type PublishedComponentSourceCutV1 = Readonly<{ sources: readonly (readonly [string, string | null])[]; sourceTreeDigest: string }>;

/** 🌳️ Matches held source lists to their receipts and rejects disagreement on any shared path. */
export async function readPublishedComponentSourceCutV1(bindings: readonly PublishedComponentSourceBindingV1[], signal?: AbortSignal): Promise<PublishedComponentSourceCutV1> {
  const sourcesByPath = new Map<string, { digest: string | null; owner: string }>();
  for (const binding of bindings) {
    try {
      const sources = parseComponentSourcesV1(await readFile(join(binding.directory, COMPONENT_SOURCES_FILE), { encoding: "utf8", signal }));
      if (sources.sourceTreeDigest !== binding.sourceTreeDigest) throw new Error("Published component source list differs from its receipt");
      for (const [path, digest] of sources.rows) {
        signal?.throwIfAborted();
        const seen = sourcesByPath.get(path);
        if (seen && seen.digest !== digest) throw new Error(`Conflicting published source ${path} in ${seen.owner} and ${binding.id}`);
        if (!seen) sourcesByPath.set(path, { digest, owner: binding.id });
      }
    } catch (cause) {
      signal?.throwIfAborted();
      throw new Error(`Unable to bind release source list for ${binding.id}: ${(cause as Error).message}`, { cause });
    }
  }
  if (!sourcesByPath.size) throw new Error("Published source cut has no rows");
  const sources = [...sourcesByPath].map(([path, { digest }]) => [path, digest] as const);
  return { sources, sourceTreeDigest: cargoProvenanceRowsDigestV1(sources) };
}

/** 🪪️ Checks the held source cut against the current checkout once per distinct path. */
export function assertPublishedComponentSourcesV1(cut: PublishedComponentSourceCutV1, checkout: string, signal?: AbortSignal): Promise<void> {
  return assertComponentCheckoutProvenanceV1(checkout, cut, signal, "live");
}

/** 🪪️ Checks every published source against the build source held by this Original. */
export async function assertPublishedHeldBuildSourcesV1(cut: PublishedComponentSourceCutV1, repositoryRoot: string, originalRoot: string, signal?: AbortSignal): Promise<void> {
  signal?.throwIfAborted();
  const authority = await snapshotPlanRootsV1(process.env, repositoryRoot);
  if (!authority.snapshot || !snapshotReadHeldV1(authority.snapshot, authority.root) || await realpath(originalRoot) !== authority.root || await realpath(repositoryRoot) !== await realpath(authority.snapshot.root)) throw new Error("Held build source authority required");
  await assertComponentCheckoutProvenanceV1(authority.snapshot.root, cut, signal, "live");
}
