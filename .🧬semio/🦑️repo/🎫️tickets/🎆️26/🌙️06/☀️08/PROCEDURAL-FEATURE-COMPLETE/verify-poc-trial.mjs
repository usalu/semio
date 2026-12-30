import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve, join } from "node:path";
import { checkSite, SITE_FILE, SITE_WARNINGS, siteSizes } from "../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/🔎️check/🟦️.ts";
import { SITE_MANIFEST } from "../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/🟦️.ts";

const [mode, directory, location = "stage"] = process.argv.slice(2);
const variants = SITE_MANIFEST.editors.map(({ variant }) => variant);
assert(mode === "preview" || mode === "editors" || variants.includes(mode), "Pass a proof scope of preview, editors, or one editor variant.");
const active = new Set(mode === "editors" ? variants : mode === "preview" ? [] : [mode]);
assert(directory, "Pass the assembled trial directory.");
assert(location === "stage" || location === "pages", "Pass a delivery location of stage or pages.");
const root = resolve(directory);
const listing = JSON.parse(await readFile(join(root, SITE_FILE), "utf8"));
assert.equal(listing.trial, true);
assert.match(listing.build, /^[a-f0-9]{16}$/u);
assert.equal(listing.host, SITE_MANIFEST.host);
assert.equal(listing.appChannel, 28);
assert.deepEqual([...listing.editors].sort(), [...variants].sort());
for (const variant of variants) {
  assert.equal(listing.availability[variant], active.has(variant), variant);
  assert.equal(listing.firstLoad[variant].length > 0, active.has(variant), variant);
}
if (active.size === 0) {
  assert.deepEqual(listing.components, []);
  assert(!listing.files.some(({ path }) => path.endsWith(".wasm") || path.startsWith("🔌️plugin-modules/")));
} else {
  const firstComponents = new Set(SITE_MANIFEST.editors.filter(({ variant }) => active.has(variant)).flatMap(({ firstLoad }) => firstLoad));
  const builtComponents = new Set(listing.components.map(({ id }) => id));
  for (const component of firstComponents) assert(builtComponents.has(component), component);
}
const findings = await checkSite(root, undefined, { strictInventory: location === "stage" });
const allowed = ({ kind, path, detail }) => SITE_WARNINGS.has(kind)
  || (kind === "placeholder" && path === SITE_FILE && detail === "a trial build")
  || (kind === "missing-editor" && (
    (variants.includes(path) && !active.has(path) && detail === "not available in this trial") ||
    (active.size === 0 && path === "" && detail === "no component modules")
  ));
assert.deepEqual(findings.filter((finding) => !allowed(finding)), []);
console.log(JSON.stringify({ mode, location, build: listing.build, ...siteSizes(root), findings }, null, 2));
