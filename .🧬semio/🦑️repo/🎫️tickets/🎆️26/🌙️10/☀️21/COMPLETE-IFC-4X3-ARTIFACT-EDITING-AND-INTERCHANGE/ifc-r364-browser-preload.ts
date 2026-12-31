/** 🧪 Runs existing targeted browser journeys against the exact integrated artifact. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { basename, dirname, resolve } from "node:path";
import { plugin } from "bun";
import { readPinnedStandaloneIfcSite } from "./ifc-pinned-standalone-site.ts";

const directory = resolve(import.meta.dirname, "🗑️generated/r364-auth");
const pin = "47a9e5e5a024f8da8f7033bedcec0848c548d071748c8ec91735532b65c9bb96";
assert.equal(resolve(process.env.IFC_POC_TEST_DIR ?? ""), directory);
assert.equal(process.env.IFC_POC_TEST_MANIFEST, pin);
await readPinnedStandaloneIfcSite(directory, pin);
const paths = new Map([
  ["native-private-label-ui-browser.test.ts", 'resolve(import.meta.dirname,"🗑️generated/held-label-ui")'],
  ["native-private-label-ui-de-browser.test.ts", 'resolve(import.meta.dirname,"🗑️generated/held-label-ui")'],
  ["native-private-label-r362-offline-browser.test.ts", 'resolve(import.meta.dirname,"🗑️generated/held-r362")'],
  ["ifc-keyboard-r363-owned-browser.test.ts", "process.env.IFC_POC_TEST_DIR=resolve(import.meta.dirname,'🗑️generated/r363-owned-canonical');"],
]);
plugin({ name: "r364-integrated-browser-receipts", setup(builder) {
  builder.onLoad({ filter: /(?:native-private-label-(?:ui(?:-de)?|r362-offline)|ifc-keyboard-r363-owned)-browser[.]test[.]ts$/u }, ({ path }) => {
    const name = basename(path), anchor = paths.get(name)!;
    const source = readFileSync(path, "utf8");
    assert.equal(source.split(anchor).length, 2, name);
    const replacement = name.startsWith("ifc-keyboard") ? "" : JSON.stringify(directory);
    return { contents: source.replace(anchor, () => replacement), loader: "ts", resolveDir: dirname(path) };
  });
}});
