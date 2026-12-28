/** 🧪️ Proves that the release config's defines fold the shell's static-site conditions, with Vite's own build as the judge. */
import assert from "node:assert/strict";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const here = fileURLToPath(new URL(".", import.meta.url)), repository = resolve(here, "../../../../../../../..");
const { build } = await import(createRequire(resolve(repository, "package.json")).resolve("vite"));
const source = readFileSync(resolve(repository, "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/✅️check-in-sync/🔸️auto-checkin-scheduler/🟦️.tsx"), "utf8");
const config = readFileSync(join(here, "release.vite.config.ts"), "utf8");
const defines = Object.fromEntries([...config.matchAll(/"(import\.meta\.env\.[A-Z_]+)": JSON\.stringify\("([^"]*)"\)/g)].map(([, key, value]) => [key, JSON.stringify(value)]));
const guard = source.match(/if \(import\.meta\.env\?\.VITE_S_SYNC_TAB === "hidden"\) return null;/)?.[0];

const built = async define => {
  const root = mkdtempSync(join(tmpdir(), "semio-define-"));
  try {
    writeFileSync(join(root, "entry.ts"), `export const tab = (): string | null => {\n  ${guard}\n  return "framework.sync.card";\n};\n`);
    const result = await build({ root, logLevel: "silent", configFile: false, define, build: { write: false, minify: "esbuild", lib: { entry: join(root, "entry.ts"), formats: ["es"] } } });
    return [result].flat()[0].output[0].code;
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
};

test("the release config hides the sync tab and the shell still guards on it", async () => {
  assert.ok(guard, "the shell no longer guards the sync tab on VITE_S_SYNC_TAB");
  assert.equal(defines["import.meta.env.VITE_S_SYNC_TAB"], JSON.stringify("hidden"));
  assert.ok(!(await built(defines)).includes("framework.sync.card"));
  assert.ok((await built({})).includes("framework.sync.card"));
});
