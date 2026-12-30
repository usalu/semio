/** 🔤️ Stages the typst guest font product into the frozen copy's products root with the repository's generator and stager. */
import { createHash } from "node:crypto";
import { mkdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

const F = "/private/tmp/claude-501/s/068211072079/scratchpad/f";
const plugin = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin";
const publication = await import(join(F, "🧰️framework/🔨️modules/🏃️process/📦️artifacts/📤️publication/🟦️.ts"));
const inventory = await import(join(F, plugin, "🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts"));
const work = join(F, ".cache/b/p/m/fonts-work"), leases = join(F, ".cache/b/l/m/data"), out = join(F, ".cache/b/p/m/infinite/release/fonts");
mkdirSync(work, { recursive: true });
mkdirSync(leases, { recursive: true });
if (!inventory.artifactFiles(work).size) throw Error("put the font product into the work folder first");
const files = inventory.artifactFiles(work);
await publication.stageArtifacts(out, "infinite:fonts", files, { leaseDirectory: leases, signal: new AbortController().signal });
for (const [name, path] of inventory.artifactFiles(out)) console.log(createHash("sha256").update(readFileSync(path)).digest("hex").slice(0, 16), name);
