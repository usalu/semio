/** 🏗️ Builds the numeric paste candidate without writing shared source. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { join, resolve, sep } from "node:path";
import { pathToFileURL } from "node:url";
import { applyNumericPasteGuard } from "./ifc-numeric-paste-overlay.ts";

const output = resolve(process.argv[2] ?? "");
assert.ok(output.startsWith(resolve(import.meta.dirname, "🗑️generated") + sep));
const root = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
const app = join(root, "app.ts"), before = await Bun.file(app).text();
const hash = (value: string) => createHash("sha256").update(value).digest("hex");
assert.equal(hash(before), "2549ab3a78b5810022f834229d1a6537838d873af5d99e445aea670aa276de22");
const after = applyNumericPasteGuard(before);
const original = Bun.build.bind(Bun);
Bun.build = options => original({ ...options, plugins: [...(options.plugins ?? []), {
  name: "ifc-numeric-paste",
  setup(builder) {
    builder.onLoad({filter: /app[.]ts$/u}, ({path}) => path === app ? {contents: after, loader: "ts", resolveDir: root} : undefined);
  },
}] });
try {
  await import(pathToFileURL(join(root, "build.ts")).href);
  console.log(JSON.stringify({before: hash(before), after: hash(after)}));
} finally { Bun.build = original; }
