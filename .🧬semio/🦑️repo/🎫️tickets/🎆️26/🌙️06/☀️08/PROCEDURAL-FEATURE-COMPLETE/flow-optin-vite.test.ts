import { test, expect } from "bun:test";
import { mkdir, mkdtemp, readdir, readFile, rm } from "node:fs/promises";
import { join } from "node:path";
import { build } from "vite";

test("only explicit packed site mode resolves the packed shell", async () => {
  const generated = join(import.meta.dirname, "🗑️generated");
  await mkdir(generated, { recursive: true });
  const root = await mkdtemp(join(generated, "flow-mode-"));
  const entry = join(process.cwd(), "🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/🟦️.tsx");
  try {
    for (const row of [{ empty: true, packed: false, expected: "none" }, { empty: false, packed: false, expected: "raw" }, { empty: false, packed: true, expected: "packed" }]) {
      const resolved: string[] = [];
      const names = new Map([["../../⚛️play-shell.tsx", "raw"], ["./🐢️deferred/⚛️packed-shell.tsx", "packed"]]);
      await build({ configFile: false, logLevel: "silent", define: { "import.meta.env.SEMIO_SITE_EMPTY_TRIAL": JSON.stringify(row.empty), "import.meta.env.SEMIO_SITE_PACKED_FLOW": JSON.stringify(row.packed) }, plugins: [{ name: "fixture-shells", enforce: "pre", resolveId(id) { const name = names.get(id); if (name) { resolved.push(name); return "\0" + name; } }, load(id) { if (id === "\0raw" || id === "\0packed") return "export const PlayShell = () => null"; } }], build: { minify: false, outDir: join(root, row.expected), lib: { entry, formats: ["es"], fileName: "entry" }, rollupOptions: { external: id => id !== entry && !names.has(id) && !id.startsWith("\0") } } });
      expect(resolved).toEqual(row.expected === "none" ? [] : [row.expected]);
      expect((await readdir(join(root, row.expected))).length).toBeGreaterThan(0);
    }
  } finally { await rm(root, { recursive: true, force: true }); }
});
