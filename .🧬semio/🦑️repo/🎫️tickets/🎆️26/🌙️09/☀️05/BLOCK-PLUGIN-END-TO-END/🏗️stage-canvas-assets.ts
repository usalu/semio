/** 🖼️ Stages the canvas runtime and guest package assets of the frozen copy from their sources with the repository's own tree plan and stager. */
import { mkdirSync } from "node:fs";
import { join } from "node:path";

const F = "/private/tmp/claude-501/s/068211072079/scratchpad/f";
const staging = await import(join(F, "🧰️framework/🔨️modules/🖼️canvas/🔌️runtime-assets/🚚️staging/🟦️.ts"));
const publication = await import(join(F, "🧰️framework/🔨️modules/🏃️process/📦️artifacts/📤️publication/🟦️.ts"));
const leases = join(F, ".cache/b/l/m/data");
mkdirSync(leases, { recursive: true });
for (const tree of staging.runtimeAssetStageTrees(join(F, ".cache/b/p/m"), "release")) {
  await publication.stageArtifacts(tree.root, tree.owner, new Map(tree.files.map((file: { name: string; source: string }) => [file.name, join(F, file.source)])), { leaseDirectory: leases, signal: new AbortController().signal });
  console.log(tree.destination, tree.files.length);
}
