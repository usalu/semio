import {validateJsonSchemaSubset} from "../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {registeredToolExecutableV1} from "../../../🧰️tools/🏃️run/🟦️.ts";
import { expect, test } from "bun:test";
import { createRequire } from "node:module";
import { readFileSync, mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { resolve, join, basename } from "node:path";
import { spawn, spawnSync } from "node:child_process";
import { existsSync, realpathSync } from "node:fs";
import { tmpdir } from "node:os";
import { stretchedBudgetMillisecondsV1 } from "../../🎚️budget/⏲️contention/🟦️.ts";

/** 🗂️ The suite's artifact directory, or the system temporary directory in a bare run. */
const artifactParent = process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir();

/** 🧒 Runs a child to its own exit and returns what it wrote; the bound only ends a child that never exits, so a loaded host delays the verdict instead of falsifying it. */
function runChildToExitV1(command: string, args: string[], cwd: string, boundMilliseconds: number): Promise<Readonly<{ status: number | null; stdout: string; stderr: string }>> {
  return new Promise((done, fail) => {
    const child = spawn(command, args, { cwd }), output = { stdout: "", stderr: "" };
    child.stdout.setEncoding("utf8").on("data", (text: string) => { output.stdout += text; });
    child.stderr.setEncoding("utf8").on("data", (text: string) => { output.stderr += text; });
    const bound = setTimeout(() => child.kill(), boundMilliseconds);
    child.on("error", error => { clearTimeout(bound); fail(error); });
    child.on("close", status => { clearTimeout(bound); done({ status, ...output }); });
  });
}

test("test commands require explicit budgets and preserve failure and cancellation", async () => {
  const owner = resolve(import.meta.dir, ".."), source = join(owner, "🟦️.ts"), require = createRequire(import.meta.url);
  const fixture = JSON.parse(readFileSync(join(owner, "🧪️tests/🧫️fixtures/🔣️.json"), "utf8"));
  const api = await import(source);
  const output = artifactParent; mkdirSync(output, { recursive: true });
  const temporary = mkdtempSync(join(output, "test-command-")), module = join(temporary, "execution.mjs");
  try {
    const bundle = await require("esbuild").build({ entryPoints: [source], outfile: module, bundle: true, platform: "node", format: "esm", metafile: true });
    const boundary = JSON.parse(readFileSync(join(owner, "🛂️import-boundary/🔣️.json"), "utf8")), boundarySchema = JSON.parse(readFileSync(join(owner, "🛂️import-boundary/🧬️schema/🔣️.json"), "utf8"));
    expect(validateJsonSchemaSubset(boundarySchema, boundary, boundarySchema)).toEqual([]);
    expect(Object.keys(bundle.metafile.inputs).filter(path => !boundary.allowed.some((entry: { prefix: string }) => path.startsWith(entry.prefix)))).toEqual([]);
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
      const child = await runChildToExitV1(runtime, ["-e", program, module, JSON.stringify(row)], temporary, stretchedBudgetMillisecondsV1(fixture.childBudgetMs));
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
