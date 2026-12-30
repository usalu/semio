/** 🧭️ Checks every repository-selected release component against its actual Cargo workspace before compilation. */
import assert from "node:assert/strict";
import { resolve } from "node:path";
import { componentPassPlanV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🟦️.ts";
import { cargoDeclaredPackageSelectionsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🟦️.ts";

const root = process.cwd();
const plan = componentPassPlanV1(root, undefined, "release");
const owners: { workspace: string; packages: number; issue: string[] }[] = [];
for (const pass of plan.passes) {
  const names = pass.packages.map(pkg => pkg.name);
  const selected = cargoDeclaredPackageSelectionsV1(root, pass.manifest, names);
  if (!selected) {
    const unresolved = pass.packages.filter(pkg => !cargoDeclaredPackageSelectionsV1(root, pass.manifest, [pkg.name])).map(pkg => pkg.name);
    owners.push({ workspace: pass.manifest, packages: names.length, issue: unresolved.length ? unresolved : ["group selection failed"] });
    continue;
  }
  const issue = pass.packages.flatMap(pkg => {
    const matches = selected.filter(entry => entry.name === pkg.name && resolve(root, entry.manifest) === resolve(root, pkg.manifest));
    return matches.length === 1 ? [] : [pkg.name];
  });
  owners.push({ workspace: pass.manifest, packages: names.length, issue });
}
const issues = owners.filter(owner => owner.issue.length);
console.log(JSON.stringify({ workspaces: owners.length, packages: owners.reduce((sum, owner) => sum + owner.packages, 0), issues }, null, 2));
assert.deepEqual(issues, []);
