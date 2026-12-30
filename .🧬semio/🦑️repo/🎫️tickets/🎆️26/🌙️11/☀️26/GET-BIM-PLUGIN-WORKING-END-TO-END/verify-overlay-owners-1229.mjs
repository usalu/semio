/** 📋️ Checks a pinned compact plan's owner registry through the repo's canonical owner law without materializing its source. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { basename, join } from "node:path";
import { landChangesetV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
import { findOwnerFindings, OWNER_TREE_POLICY, readOwnerTree } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🧾️registry-consistency/🟦️.ts";

const [root, overlay, planPath, pin] = process.argv.slice(2);
assert.ok(root && overlay && planPath && /^[a-f0-9]{64}$/u.test(pin ?? ""), "Provide live, overlay, exact plan path and SHA-256");
const hash = bytes => createHash("sha256").update(bytes).digest("hex");
const bytes = readFileSync(planPath);
assert.equal(hash(bytes), pin);
const plan = JSON.parse(bytes.toString("utf8"));
const paths = new Map(plan.stages.flat().map(row => [row.path, row]));
const compact = existsSync(join(overlay, "01", "stage.json")) ? new Map(
  readdirSync(overlay).sort().flatMap(name => [...landChangesetV1(join(overlay, name)).bytes]),
) : null;
const overlayRead = path => {
  const bytes = compact ? compact.get(path) : readFileSync(join(overlay, path));
  assert.ok(bytes, `Missing compact staged owner input: ${path}`);
  return Buffer.from(bytes);
};
const registryPath = "📋️build-owners.json";
const liveBytes = readFileSync(join(root, registryPath));
const live = JSON.parse(liveBytes.toString("utf8"));
const overlayOwners = JSON.parse(overlayRead(registryPath).toString("utf8"));
const expected = paths.get(registryPath);
assert.equal(hash(liveBytes), expected.before, "Live registry changed");
const known = new Set(live.owners.map(row => row.name));
const added = overlayOwners.owners.filter(row => !known.has(row.name)).sort((a, b) => Buffer.compare(Buffer.from(a.name), Buffer.from(b.name)));
const registry = { ...live, owners: [...live.owners, ...added] };
assert.equal(hash(JSON.stringify(registry, null, 2) + "\n"), expected.after, "Prepared registry differs from the planned bytes");

const base = readOwnerTree(root);
const manifests = new Set(base.manifests), parents = new Set();
for (const [path, row] of paths) {
  if (!row.after) manifests.delete(path);
  else {
    if (["Cargo.toml", "📋️project.json"].includes(basename(path))) manifests.add(path);
    const parts = path.split("/");
    for (let depth = 1; depth < parts.length; depth++) parents.add(parts.slice(0, depth).join("/"));
  }
}
const tree = {
  manifests: [...manifests],
  exists(path) { return paths.has(path) ? paths.get(path).after !== null : parents.has(path) || base.exists(path); },
  file(path) { return paths.has(path) ? paths.get(path).after !== null : base.file(path); },
  tracked(path) { return paths.has(path) || base.tracked(path); },
  ignored(path) { return !paths.has(path) && base.ignored(path); },
  read(path) {
    const row = paths.get(path);
    if (!row) return base.read(path);
    if (!row.after) return undefined;
    const source = overlayRead(path);
    assert.equal(hash(source), row.after, `Owner manifest input differs from plan: ${path}`);
    return source.toString("utf8");
  },
};
const before = findOwnerFindings(live, base, OWNER_TREE_POLICY);
const after = findOwnerFindings(registry, tree, OWNER_TREE_POLICY);
const prior = new Set(before.map(row => JSON.stringify(row)));
const introduced = after.filter(row => !prior.has(JSON.stringify(row)));
console.log(JSON.stringify({ plan: pin, liveOwners: live.owners.length, cumulativeOwners: registry.owners.length, liveFindings: before.length, cumulativeFindings: after.length, introduced: introduced.slice(0, 25), remainingIntroduced: Math.max(0, introduced.length - 25) }, null, 2));
process.exitCode = introduced.length ? 1 : 0;
