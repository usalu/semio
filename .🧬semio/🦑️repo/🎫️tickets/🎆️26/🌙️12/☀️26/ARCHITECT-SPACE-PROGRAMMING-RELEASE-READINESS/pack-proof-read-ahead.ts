import assert from "node:assert/strict";
import { mkdtemp, realpath } from "node:fs/promises";
import { join, resolve } from "node:path";
import { packStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📦️pack/🟦️.ts";
import { verifyStaticSiteInputs } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🎛️sites/🟦️.ts";
import sites from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🎛️sites/🔣️.json" with { type: "json" };

const workspace = resolve(import.meta.dir, "../../../../../../..");
const source = join(import.meta.dir, "🗑️generated", "p0");
const parent = await realpath(join(workspace, ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️29/PAGES-RUN/🗑️generated"));
const site = sites.programming;
await verifyStaticSiteInputs(source, site.requiredFiles);
const out = join(await mkdtemp(join(parent, "ra-")), "p");
const manifest = await packStaticSite({
  source, out, documentStorage: site.documentStorage, versioned: site.versioned,
});
assert.ok(manifest.release);
assert.ok(manifest.files.some(file => file.load === "startup" && file.parts.length > 1));
console.log(JSON.stringify({ staged: out, release: manifest.release, splitFiles: manifest.files.length }));
