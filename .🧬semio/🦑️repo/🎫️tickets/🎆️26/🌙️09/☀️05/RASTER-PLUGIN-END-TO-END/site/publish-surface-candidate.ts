import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { cpSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { stageVerifiedArtifactsV1 } from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/📤️publication/🟦️.ts";

/** 📦️ Publishes the packed surface candidate and retains the other engine packages unchanged. */
const candidate = process.argv[3] ?? "surface-gate";
assert.match(candidate, /^[a-z][a-z0-9-]*$/u);
const base = join(fileURLToPath(new URL("../🗑️generated/", import.meta.url)), candidate);
const surface = "c31d3002bfa916304f57c297";
const source = join(base, "wasm-packages", surface);
const names = readdirSync(source).sort();
assert.deepEqual(names, ["framework_surface.d.ts", "framework_surface.js", "framework_surface_bg.wasm", "framework_surface_bg.wasm.d.ts", "package.json"]);
const files = new Map(names.map(name => [name, join(source, name)]));
const hashes = new Map([...files].map(([name, path]) => [name, createHash("sha256").update(readFileSync(path)).digest("hex")]));
assert.equal(hashes.get("framework_surface_bg.wasm"), process.argv[2], "Surface engine must match the pinned build output");
const admitted = join(base, "admitted");
await stageVerifiedArtifactsV1(join(admitted, surface), "🧰️framework/🔨️modules/🗺️surface/📦️packages/🦀️rust/Cargo.toml:wasm-package", files, hashes, { leaseDirectory: join(base, "leases"), immutable: true });
for (const sibling of ["901f7777ac37d0b41cc143fe", "0eac234ec2c308c96333b196"]) cpSync(join(base, "wasm-packages", sibling), join(admitted, sibling), { recursive: true, force: false });
console.log("Verified surface package and retained its editor and graph peers.");
