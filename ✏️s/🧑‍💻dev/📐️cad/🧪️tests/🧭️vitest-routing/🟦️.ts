import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join, relative, resolve, sep } from "node:path";
import { pathToFileURL } from "node:url";
import corpus from "../🧫️fixtures/🧭️vitest-routing/🔣️.json";

const root = resolve(import.meta.dirname, "../../../../..");
const library = join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file");

/** 🧭️ The cad-js vitest suites route to their vitest config in `repo test-file`, agreeing with an independent glob reading of the config's include patterns. */
test("cad-js vitest suites are owned by the declared vitest config", async () => {
  const { readTestFileVitestOwnersV1 } = await import(pathToFileURL(join(library, "🧪️vitest/🟦️.ts")).href);
  const policy = JSON.parse(readFileSync(join(library, "🔣️.json"), "utf8"));
  const files = [...corpus.owned, ...corpus.unowned];
  const owners = (await readTestFileVitestOwnersV1(root, files, policy)) as Map<string, { root: string; config: string }>;
  const declared = (await import(pathToFileURL(join(root, corpus.project, corpus.config)).href)).default as { test: { environment: string } };
  const environment = declared.test.environment === "node" ? "node" : "dom";
  for (const file of corpus.owned) expect(owners.get(file), file).toEqual({ root: corpus.project, config: corpus.config, environment });
  for (const file of corpus.unowned) expect(owners.has(file), file).toBe(false);
});

test("the declared config selects only root-relative include patterns that Bun's glob also matches", async () => {
  const config = (await import(pathToFileURL(join(root, corpus.project, corpus.config)).href)).default as { test: { root: string; include: string[] } };
  for (const pattern of config.test.include) expect(pattern.startsWith("/"), pattern).toBe(false);
  for (const file of corpus.owned) {
    const inside = relative(config.test.root, join(root, file)).split("\\").join("/");
    expect(config.test.include.some(pattern => new Bun.Glob(pattern).match(inside)), file).toBe(true);
  }
});

test("every file the declared config selects routes to that config", async () => {
  const { readTestFileVitestOwnersV1 } = await import(pathToFileURL(join(library, "🧪️vitest/🟦️.ts")).href);
  const policy = JSON.parse(readFileSync(join(library, "🔣️.json"), "utf8"));
  const config = (await import(pathToFileURL(join(root, corpus.project, corpus.config)).href)).default as { test: { root: string; include: string[]; includeSource: string[] } };
  const selected = new Set<string>();
  for (const pattern of [...config.test.include, ...config.test.includeSource]) {
    const parts = pattern.split("/"), fixed = parts.findIndex(part => /[*?{[]/.test(part));
    if (fixed === -1) { selected.add(relative(root, resolve(config.test.root, pattern)).split(sep).join("/")); continue; }
    const base = resolve(config.test.root, parts.slice(0, fixed).join("/"));
    for (const match of new Bun.Glob(parts.slice(fixed).join("/")).scanSync({ cwd: base, onlyFiles: true })) selected.add(relative(root, join(base, match)).split(sep).join("/"));
  }
  expect(selected.size).toBeGreaterThanOrEqual(corpus.owned.length);
  const owners = (await readTestFileVitestOwnersV1(root, [...selected], policy)) as Map<string, unknown>;
  expect([...selected].filter(file => !owners.has(file))).toEqual([]);
});
