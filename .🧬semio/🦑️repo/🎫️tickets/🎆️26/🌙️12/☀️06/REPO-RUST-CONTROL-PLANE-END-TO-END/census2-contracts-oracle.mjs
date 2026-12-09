import { writeFileSync, mkdirSync } from "node:fs";
import { dirname, posix } from "node:path";
const L = "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔍️discovery/";
const { exactOwnerPath, parseCurrentJcoPackageDestination } = await import(L + "📦️package-projection-contracts/🟦️.ts");
const { pathBudgetCodes } = await import(L + "📏️path-budget/🟦️.ts");
const { loadTaxonomy } = await import(L + "🔐️taxonomy-authority/🟦️.ts");
const taxonomy = loadTaxonomy();
const policy = taxonomy.collisionPolicy;
const paths = ["", "a", "a/b", "/a", "a//b", "a/./b", "a/../b", "a\\b", "a\u0001b", "compose", "compose/x", "temp/compose", "temp/compose/y", "temp", "composer/x", "🧰️framework/🛍️products/x/📦️packages/🦀️rust/Cargo.toml", "a/", "./a"];
const long = "x".repeat(policy.maxComponentUtf8Bytes + 1), wide = Array.from({ length: 80 }, () => "abcd").join("/") + "/" + "y".repeat(40);
const budgets = ["short", long, "a/" + long + "/b", wide, "🧰️".repeat(130), "é".repeat(Math.floor(policy.maxComponentUtf8Bytes / 2) + 1), "a\\" + long];
const current = taxonomy.generatorContracts["jco-package-adapter"].currentPackageDestination;
const destinations = [current, { ...current, adapterPath: "other/🦀️.rs" }, null, [], "x", { ...current, extra: 1 }, (({ kind, ...rest }) => rest)(current)];
const relatives = [["a/b", "a/c"], ["a/b/c", "a"], ["a", "a/b/c"], [".", "a/b"], ["a/b", "."], ["a/b", "a/b"], ["x/y", "p/q/r"], ["🧰️a/b", "🧰️a/c/d"]];
const outcome = (run) => { try { return { ok: run() }; } catch (error) { return { error: String(error.message) }; } };
const fixture = {
  collisionPolicy: policy,
  exactOwnerPath: paths.map((path) => ({ path, expected: exactOwnerPath(path) })),
  pathBudget: budgets.map((path) => ({ path, expected: pathBudgetCodes(path, policy) })),
  currentDestination: destinations.map((input) => ({ input, expected: outcome(() => { const r = parseCurrentJcoPackageDestination(input); return Object.fromEntries(Object.entries(r).sort()); }) })),
  posix: relatives.map(([from, to]) => ({ from, to, relative: posix.relative(from, to), fromDirname: posix.dirname(from) })),
};
mkdirSync(dirname(process.argv[2]), { recursive: true });
writeFileSync(process.argv[2], JSON.stringify(fixture, null, 1) + "\n");
console.error(fixture.exactOwnerPath.filter((r) => r.expected).length, "valid paths;", fixture.pathBudget.map((r) => r.expected.join("+") || "-").join(" "));
