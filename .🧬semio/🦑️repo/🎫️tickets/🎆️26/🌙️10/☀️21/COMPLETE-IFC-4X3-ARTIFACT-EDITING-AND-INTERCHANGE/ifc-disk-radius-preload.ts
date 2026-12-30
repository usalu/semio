import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { plugin } from "bun";
const root = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any"), target = resolve(root, "🧪️prototype/disk-radius-edit.ts"), source = readFileSync(new URL("./ifc-disk-radius-candidate.ts", import.meta.url), "utf8");
plugin({ name: "disk-radius-ticket", setup(builder) { builder.onResolve({ filter: /disk-radius-edit[.]ts$/u }, () => ({ path: target })); builder.onLoad({ filter: /disk-radius-edit[.]ts$/u }, () => ({ contents: source, loader: "ts", resolveDir: resolve(root, "🧪️prototype") })); } });
