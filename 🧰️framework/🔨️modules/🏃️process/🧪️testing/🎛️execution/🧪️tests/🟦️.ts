import {registeredToolExecutableV1} from "../../../🧰️tools/🏃️run/🟦️.ts";
import { expect, test } from "bun:test";
import { createRequire } from "node:module";
import { readFileSync, mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { resolve, join, basename } from "node:path";
import { spawnSync } from "node:child_process";
import { existsSync, realpathSync } from "node:fs";
import { tmpdir } from "node:os";

/** 🗂️ The suite's artifact directory, or the system temporary directory in a bare run. */
const artifactParent = process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir();

test("test commands require explicit budgets and preserve failure and cancellation", async () => {
  const owner = resolve(import.meta.dir, ".."), source = join(owner, "🟦️.ts"), require = createRequire(import.meta.url);
  const fixture = JSON.parse(readFileSync(join(owner, "🧪️tests/🧫️fixtures/🔣️.json"), "utf8"));
  const api = await import(source);
  const output = artifactParent; mkdirSync(output, { recursive: true });
  const temporary = mkdtempSync(join(output, "test-command-")), module = join(temporary, "execution.mjs");
  try {
    const bundle = await require("esbuild").build({ entryPoints: [source], outfile: module, bundle: true, platform: "node", format: "esm", metafile: true });
    expect(Object.keys(bundle.metafile.inputs).every(path => path.startsWith("🧰️framework/🔨️modules/🏃️process/")||path.startsWith("🧰️framework/🔨️modules/⚙️runtime/")||path.startsWith("🧰️framework/🔨️modules/🧬️schema/✅️validator/")||path.startsWith("🧰️framework/📦️packages/🟦️typescript/⚙️runtime/"))).toBe(true);
    for (const row of fixture.cases) {
      if (!row.throwOnFailure) continue;
      const cancellation = new AbortController(), timer = row.abortMs === null ? undefined : setTimeout(() => cancellation.abort(), row.abortMs);
      let observed = "success";
      try { await api.runBudgetedTestCommand("node", ["-e", row.program], { cwd: temporary, budgetMs: row.budgetMs, signal: cancellation.signal, throwOnFailure: row.throwOnFailure }); }
      catch (error) { observed = String(error); }
      finally { if (timer) clearTimeout(timer); }
      expect(observed).toContain(row.expected);
    }
    for (const runtime of [process.execPath, "node"]) for (const row of fixture.cases) {
      const program = `const row=JSON.parse(process.argv[2]),cancellation=new AbortController();if(row.abortMs!==null)setTimeout(()=>cancellation.abort(),row.abortMs);import(require('node:url').pathToFileURL(process.argv[1]).href).then(async api=>{try{await api.runBudgetedTestCommand('node',['-e',row.program],{cwd:process.cwd(),budgetMs:row.budgetMs,signal:cancellation.signal,throwOnFailure:row.throwOnFailure});console.log('success')}catch(error){console.log(String(error))}});`;
      const child = spawnSync(runtime, ["-e", program, module, JSON.stringify(row)], { cwd: temporary, encoding: "utf8", timeout: 4000 });
      expect(child.status, child.stderr).toBe(row.throwOnFailure ? 0 : row.exitCode);
      if (row.throwOnFailure) expect(child.stdout).toContain(row.expected);
    }
    const oracle = spawnSync(registeredToolExecutableV1("node"), ["-e", fixture.cases[1].program], { cwd: temporary, encoding: "utf8" }); expect(oracle.status).toBe(fixture.cases[1].exitCode);
    await expect(api.runBudgetedTestCommand("node", ["-e", ""], { cwd: temporary, budgetMs: -1, throwOnFailure: true })).rejects.toThrow("Invalid test command budget");
  } finally { rmSync(temporary, { recursive: true, force: true }); }
}, 60000);


test("a scratch root is removed on disposal and a second disposal is refused", async () => {
  const api = await import(join(resolve(import.meta.dir, ".."), "🟦️.ts"));
  const root = api.createTestScratchRootV1(artifactParent, "scratch-dispose-");
  expect(existsSync(root)).toBe(true);
  api.disposeTestScratchRootV1(root);
  expect(existsSync(root)).toBe(false);
  expect(() => api.disposeTestScratchRootV1(root)).toThrow("Scratch root created by createTestScratchRootV1 required");
}, 60000);
