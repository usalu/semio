/** 📏️ Reads a Pages inventory and exercises the live final and journal path validators. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const live = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📤️installation/🟦️.ts");
const { assertStaticSitePathsV1, assertStaticSiteInstallationPathsV1 } = await import(live);
const ticket = dirname(fileURLToPath(import.meta.url));
const checkout = resolve(process.argv[2] ?? "../layout.semio-tech.com");
const manifest = JSON.parse(await readFile(join(checkout, ".semio-site.json"), "utf8"));
const paths = [...manifest.files.map(({ path }) => path), ".semio-site.json"];
const row = (label, root, inventory = paths) => {
  const max = prefix => Math.max(...inventory.map(path => join(prefix, path).length));
  const checked = callback => { try { callback(root, inventory); return undefined; } catch (error) { return error.message; } };
  const finalError = checked(assertStaticSitePathsV1);
  const installationError = checked(assertStaticSiteInstallationPathsV1);
  return { label, root, final: max(root), journal: max(root + ".publishing/new"),
    overJournalLimit: inventory.filter(path => join(root + ".publishing", "new", path).length > 256).length,
    finalError, installationError };
};
const generated = join(ticket, "🗑️generated");
const candidate = join(generated, "c-closure");
const synthetic = "x".repeat(250 - candidate.length - 1);
const boundary = row("specimen: complete tree fits; journal does not", candidate, [synthetic]);
assert.equal(boundary.final, 250);
assert.equal(boundary.journal, 265);
assert.equal(boundary.finalError, undefined);
assert.match(boundary.installationError, /Path exceeds 256 characters/u);
for (const outcome of [
  row("candidate", candidate), row("one-letter candidate", join(generated, "c")),
  row("direct short private staging", join(generated, ".s-ABCDEF")),
  row("Pages checkout", checkout), boundary,
]) console.log(JSON.stringify(outcome));

const nativeNames = new Intl.Collator("en", { sensitivity: "accent", usage: "search" });
const law = JSON.parse(await readFile(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/🧪️tests/portable-paths.json"), "utf8"));
function conflicts(leftPath, rightPath) {
  const left = leftPath.split("/"), right = rightPath.split("/");
  for (let at = 0; at < Math.min(left.length, right.length); at++) {
    if (nativeNames.compare(left[at], right[at]) !== 0) return false;
    if (left[at] !== right[at]) return true;
  }
  return left.length !== right.length;
}
for (const row of law.invalid) assert.ok(conflicts(...row.paths), row.id);
for (const [index, path] of law.valid.entries()) {
  for (const other of law.valid.slice(index + 1)) assert.ok(!conflicts(path, other), path);
}
console.log("ICU route comparison independently matched every portable collision and valid sibling in the neutral fixture.");
