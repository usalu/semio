import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join, resolve, sep } from "node:path";
import { assertStaticSiteInstallationPathsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📤️installation/🟦️.ts";

const fixture = JSON.parse(await readFile(new URL("./draw-install-path-budget-dec30.json", import.meta.url), "utf8"));
const target = resolve(".cache", "path-budget-fixture"), prefix = join(target + ".publishing", "new") + sep;
for (const row of fixture.cases) {
  const available = row.units - prefix.length;
  const name = row.emoji ? "😀".repeat(Math.floor(available / 2)) + "x".repeat(available % 2) : "x".repeat(available);
  assert.equal((prefix + name).length, row.units, row.id);
  if (row.valid) assert.doesNotThrow(() => assertStaticSiteInstallationPathsV1(target, [name]), row.id);
  else assert.throws(() => assertStaticSiteInstallationPathsV1(target, [name]), /256/, row.id);
}
console.log(`Checked ${fixture.cases.length} native installation path cases`);
