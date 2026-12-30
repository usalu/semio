import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { chmod, mkdir, mkdtemp, readFile, rm, symlink, unlink, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { assertBrowserSuiteDependenciesV1, browserSuiteIdentityV1, captureBrowserSuiteV1 } from "./bim-browser-suite.mjs";

const ticket = dirname(fileURLToPath(import.meta.url));
const generated = join(ticket, process.argv.includes("--never") ? "unused" : String.fromCodePoint(0x1f5d1, 0xfe0f) + "generated");

test("suite captures the exact authored closure and loads the copied runner", async () => {
  await mkdir(generated, { recursive: true });
  const folder = await mkdtemp(join(generated, "bt-"));
  let suite;
  try {
    const identity = await browserSuiteIdentityV1();
    const bytes = Buffer.from(JSON.stringify(identity.manifest, null, 2) + "\n");
    expect(createHash("sha256").update(bytes).digest("hex")).toBe(identity.digest);
    expect(identity.manifest.files.map(row => row.path)).toContain("bim_oracle_paths.py");
    suite = await captureBrowserSuiteV1({ folder, sourceRoot: resolve(".") });
    expect(suite.digest).toBe(identity.digest);
    expect(suite.manifest).toEqual(identity.manifest);
    expect(await suite.verify()).toBe(true);
    const runner = await import(suite.root + "/bim-acceptance-runner.mjs");
    expect((await runner.expectedGapChecksV1("gaps-files")).some(row => row.check === "surface-role-round-trip")).toBe(true);
    expect(await readFile(join(suite.root, "bim-acceptance-gaps.ts"))).toEqual(await readFile(join(ticket, "bim-acceptance-gaps.ts")));
    await suite.close();
    await expect(suite.verify()).rejects.toThrow("closed");
  } finally { await suite?.close(); await rm(folder, { recursive: true, force: true }); }
});

test("capsule detects modified and injected executable bytes", async () => {
  await mkdir(generated, { recursive: true });
  const folder = await mkdtemp(join(generated, "bt-"));
  let suite;
  try {
    suite = await captureBrowserSuiteV1({ folder, sourceRoot: resolve(".") });
    const path = join(suite.root, "bim-smoke-mode.mjs"), original = await readFile(path);
    await chmod(path, 0o644); await writeFile(path, "export const changed = true;"); await chmod(path, 0o444);
    await expect(suite.verify()).rejects.toThrow("changed");
    await chmod(path, 0o644); await writeFile(path, original); await chmod(path, 0o444);
    await chmod(suite.root, 0o755); await writeFile(join(suite.root, "injected.mjs"), ""); await chmod(suite.root, 0o555);
    await expect(suite.verify()).rejects.toThrow("Unexpected suite entry");
  } finally { await suite?.close(); await rm(folder, { recursive: true, force: true }); }
});

test("capsule detects candidate link replacement", async () => {
  await mkdir(generated, { recursive: true });
  const folder = await mkdtemp(join(generated, "bt-"));
  let suite;
  try {
    suite = await captureBrowserSuiteV1({ folder, sourceRoot: resolve(".") });
    const capsule = resolve(suite.root, "../../../../../../.."), link = join(capsule, "node_modules");
    await chmod(capsule, 0o755); await unlink(link);
    await symlink(resolve("."), link, process.platform === "win32" ? "junction" : "dir");
    await chmod(capsule, 0o555);
    await expect(suite.verify()).rejects.toThrow("candidate link changed");
  } finally { await suite?.close(); await rm(folder, { recursive: true, force: true }); }
});

test("closure rejects unknown local JavaScript and Python imports", () => {
  const item = (path: string, value: string) => [{ path, bytes: Buffer.from(value) }];
  expect(() => assertBrowserSuiteDependenciesV1(item("bim-browser-smoke.ts", 'import "./unreviewed.mjs";'))).toThrow("Unreviewed");
  expect(() => assertBrowserSuiteDependenciesV1(item("bim-world-format-oracle.py", "from bim_unreviewed import run"))).toThrow("Unreviewed Python");
  expect(() => assertBrowserSuiteDependenciesV1(item("bim-world-format-oracle.py", "from bim_oracle_paths import bim_model_oracle_root"))).not.toThrow();
});

test("an aborted capture creates no executable capsule", async () => {
  const controller = new AbortController(); controller.abort();
  await expect(captureBrowserSuiteV1({ folder: generated, sourceRoot: resolve("."), signal: controller.signal })).rejects.toThrow();
});
