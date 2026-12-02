import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createServer } from "vite";
import { expect, test } from "bun:test";
import { semioSourceFreshnessVitePlugins, semioSourceWatchVitePlugin } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔌️vite-plugins/🔖️source-freshness/🟦️.ts";

const write = (file: string, text: string): string => (mkdirSync(join(file, ".."), { recursive: true }), writeFileSync(file, text), file);
const pause = (milliseconds: number) => new Promise((resolve) => setTimeout(resolve, milliseconds));

async function unrelatedReloads(plugins: (root: string) => unknown[]): Promise<number> {
  const root = realpathSync(mkdtempSync(join(tmpdir(), "control-"))), info: string[] = [];
  try {
    const app = join(root, "app");
    write(join(app, "tsconfig.json"), "{}"); write(join(app, "index.html"), "<p>x</p>"); write(join(app, "main.ts"), "export const value: number = 1;");
    const unrelated = write(join(root, "cad/tsconfig.json"), "{}");
    const logger = { hasWarned: false, info: (message: string) => { info.push(message); }, warn() {}, warnOnce() {}, error() {}, clearScreen() {}, hasErrorLogged: () => false };
    const server = await createServer({ root: app, configFile: false, logLevel: "silent", customLogger: logger as never, cacheDir: join(root, ".vite"), optimizeDeps: { noDiscovery: true, include: [] }, server: { host: "127.0.0.1", watch: null, hmr: false, middlewareMode: true }, plugins: plugins(root) as never });
    try {
      await server.transformRequest("/main.ts");
      const own = join(app, "tsconfig.json"), count = () => info.filter((line) => line.includes("changed tsconfig file detected")).length;
      for (const deadline = Date.now() + 20_000; count() === 0 && Date.now() < deadline; await pause(100)) writeFileSync(own, `{ "n": ${Date.now()} }`);
      const before = count();
      for (let index = 0; index < 5; index++) { writeFileSync(unrelated, `{ "n": ${index} }`); await pause(150); }
      await pause(1_500);
      return count() - before;
    } finally { await server.close(); }
  } finally { rmSync(root, { recursive: true, force: true }); }
}

test("control: without the closure gate an unrelated tsconfig reloads pages (the old behaviour)", async () => {
  const reloads = await unrelatedReloads((root) => [semioSourceWatchVitePlugin({ repoRoot: root })]);
  console.log("[control] ungated unrelated reloads:", reloads);
  expect(reloads).toBeGreaterThan(0);
}, 60_000);

test("treatment: with the closure gate it does not", async () => {
  const reloads = await unrelatedReloads((root) => semioSourceFreshnessVitePlugins({ repoRoot: root }));
  console.log("[control] gated unrelated reloads:", reloads);
  expect(reloads).toBe(0);
}, 60_000);
