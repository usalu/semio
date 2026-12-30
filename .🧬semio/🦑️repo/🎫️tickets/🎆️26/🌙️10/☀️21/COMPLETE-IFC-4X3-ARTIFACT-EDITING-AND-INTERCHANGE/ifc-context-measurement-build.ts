import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dirname, join, resolve, sep } from "node:path";
import { pathToFileURL } from "node:url";
import { createHash } from "node:crypto";
import plan from "./🗑️generated/ifc-context-measurement-plan.json";

const generated = resolve(import.meta.dirname, "🗑️generated");
const destination = resolve(process.argv[2]!);
assert.ok(destination.startsWith(generated + sep));
const updates = new Map<string, string>();
for (const [index, item] of plan.changes.entries()) {
  const file = resolve(item.file);
  const bytes = readFileSync(join(generated, `ifc-context-retirement-${index}-after.ts`));
  assert.equal(createHash("sha256").update(readFileSync(file)).digest("hex"), item.from);
  assert.equal(createHash("sha256").update(bytes).digest("hex"), item.to);
  updates.set(file, bytes.toString("utf8"));
}
const build = Bun.build.bind(Bun);
Bun.build = options => build({
  ...options,
  plugins: [...(options.plugins ?? []), {
    name: "measurement-context-shadow",
    setup(builder) {
      builder.onLoad({ filter: /\.ts$/u }, ({ path }) => {
        const contents = updates.get(resolve(path));
        return contents === undefined ? undefined : { contents, loader: "ts", resolveDir: dirname(path) };
      });
    },
  }],
});
try {
  await import(pathToFileURL(join(dirname(plan.changes[0]!.file), "build.ts")).href);
} finally {
  Bun.build = build;
}
