/** 📋️ Read-only: what the repo's own registry check says `📋️build-owners.json` is missing or names wrongly; writes nothing. */
import { join } from "node:path";
import { pathToFileURL } from "node:url";

const workspace = process.cwd();
const library = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/";
const { checkBuildOwnerRegistry } = await import(pathToFileURL(join(workspace, library, "🏗️build/🕸️graph/🧾️registry-consistency/🟦️.ts")).href);
const { findings } = checkBuildOwnerRegistry(workspace);
const kinds: Record<string, number> = {};
for (const finding of findings) kinds[finding.kind] = (kinds[finding.kind] ?? 0) + 1;
console.log(JSON.stringify({ findings: findings.length, kinds, raster: findings.filter((finding: { path?: string; owner?: string }) => `${finding.path ?? ""} ${finding.owner ?? ""}`.includes("raster")).map((finding: { kind: string; path?: string; owner?: string; detail: string }) => `${finding.kind} ${finding.path ?? finding.owner} :: ${finding.detail}`.slice(0, 260)) }, null, 1));
