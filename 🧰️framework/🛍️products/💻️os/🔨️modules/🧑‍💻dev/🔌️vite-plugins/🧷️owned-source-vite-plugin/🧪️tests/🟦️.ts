/** 🧷️ A serving run that owns a source snapshot serves every workspace source file from it, through a real Vite server.
 * @see ./🔣️.json
 * @see ./🐍️.py */
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { expect, test } from "bun:test";
import { createServer, type PluginOption } from "vite";
import { testPythonV1 } from "../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import { ownedSourceVitePlugins } from "../🟦️.ts";
import policy from "../🔣️.json" with { type: "json" };
import cases from "./🔣️.json" with { type: "json" };

const write = (root: string, files: Readonly<Record<string, string>>): void => { for (const [name, text] of Object.entries(files)) { mkdirSync(dirname(join(root, name)), { recursive: true }); writeFileSync(join(root, name), text); } };

const serving = async <T>(root: string, plugins: PluginOption[], body: (serve: (url: string) => Promise<string>) => Promise<T>): Promise<T> => {
  const server = await createServer({ root, configFile: false, logLevel: "silent", server: { middlewareMode: true, watch: null, hmr: false }, optimizeDeps: { noDiscovery: true, include: [] }, plugins });
  try { return await body(async (url) => (await server.transformRequest(url))!.code); } finally { await server.close(); }
};

test("the independent oracle agrees with the fixture", () => {
  const run = spawnSync(testPythonV1(), ["-I", join(import.meta.dir, "🐍️.py"), join(import.meta.dir, "🔣️.json")], { encoding: "utf8" });
  expect(run.stderr).toBe("");
  expect(run.status).toBe(0);
});

test("resolution and content of workspace sources come from the owned snapshot", async () => {
  const base = realpathSync(mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(), "ov-"))), live = join(base, "live"), frozen = join(base, "frozen");
  try {
    write(live, cases.frozen);
    write(frozen, cases.frozen);
    write(live, cases.live.write);
    for (const name of cases.live.remove) rmSync(join(live, name));
    expect(policy.environmentVariable).toBe(cases.environmentVariable);
    await serving(live, ownedSourceVitePlugins(live, frozen), async (serve) => {
      expect(await serve("/src/entry.ts")).toContain("/src/renamed.ts");
      for (const [url, marker] of Object.entries(cases.served)) expect(await serve(url), url).toContain(marker);
      for (const name of cases.refused) await expect(serve(`/${name}`)).rejects.toThrow(name);
    });
    expect(ownedSourceVitePlugins(live, undefined)).toEqual([]);
    await serving(live, ownedSourceVitePlugins(live, undefined), async (serve) => {
      for (const [url, marker] of Object.entries(cases.interactive)) expect(await serve(url), url).toContain(marker);
    });
    expect(() => ownedSourceVitePlugins(live, live)).toThrow();
  } finally {
    rmSync(base, { recursive: true, force: true });
  }
}, 60_000);
