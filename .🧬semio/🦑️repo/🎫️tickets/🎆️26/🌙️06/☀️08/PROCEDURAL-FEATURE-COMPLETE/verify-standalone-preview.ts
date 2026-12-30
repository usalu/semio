import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { checkSite, resourceReferences, SITE_FILE, siteSizes, type SiteDescription } from "../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/🔎️check/🟦️.ts";

const [, , directory, ...flags] = process.argv;
assert(directory && flags.every(flag => flag === "--portable" || flag === "--startup-digests"));
const portable = flags.includes("--portable");
const startupDigests = flags.includes("--startup-digests");
const root = resolve(directory);
const listing = JSON.parse(await readFile(join(root, SITE_FILE), "utf8")) as SiteDescription;
assert(listing.build && /^[0-9a-f]{16}$/u.test(listing.build));
assert.equal(listing.trial, true);
assert.deepEqual(listing.availability, { generation3d: false, generation2d: false });
assert.deepEqual(listing.components, []);
assert(listing.files.every(({ path }) => !/\.wasm(?:\.gz\.bin)?$/u.test(path)));
const findings = await checkSite(root, undefined, { strictInventory: true });
assert.deepEqual(findings.map(({ kind, path, detail }) => [kind, path, detail]).sort(), [
  ["missing-editor", "", "no component modules"],
  ["missing-editor", "generation2d", "not available in this trial"],
  ["missing-editor", "generation3d", "not available in this trial"],
  ["placeholder", SITE_FILE, "a trial build"],
]);
if (portable) {
  for (const { path } of listing.files) {
    if (!path.endsWith(".css")) continue;
    const css = await readFile(join(root, path), "utf8");
    const external = resourceReferences(path, css).filter(reference => reference.startsWith("/"));
    assert.deepEqual(external, [], `Site stylesheet references the origin root: ${path}`);
  }
}
const startup = listing.previewStartup;
if (startupDigests) {
  assert(startup?.some(row => row.path === "index.html"), "The preview startup closure needs its stamped document.");
  assert(startup.some(row => row.path.endsWith(".js")) && startup.some(row => row.path.endsWith(".css")), "The preview startup closure needs its script and stylesheet.");
  const inventory = new Map(listing.files.map(row => [row.path, row.bytes]));
  let previous = "";
  for (const { path, bytes, sha256 } of startup) {
    assert(path > previous, `Invalid startup order or duplicate path: ${path}`);
    previous = path;
    assert.equal(inventory.get(path), bytes, `Missing startup inventory record: ${path}`);
    const body = await readFile(join(root, path));
    assert.equal(body.byteLength, bytes, `Startup byte extent differs: ${path}`);
    assert.equal(Buffer.from(await crypto.subtle.digest("SHA-256", new Uint8Array(body))).toString("hex"), sha256, `Startup SHA-256 differs: ${path}`);
  }
}
console.log(JSON.stringify({ root, build: listing.build, channel: listing.appChannel, portable, ...(startupDigests ? { startupFiles: startup!.length } : {}), ...siteSizes(root) }));
