// Runs the TypeScript SchemaScript on the REAL checkout in the non-mutating modes and records stdout/exit/report files.
// Usage: bun workspace-port-c-catalog-real-ts.ts <outDir>
import { mkdirSync, writeFileSync } from "node:fs";
const REAL = "/Users/ueli/Documents/semio";
const { SchemaScript } = await import(`${REAL}/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🧬️schema/🟦️.ts`);
const outDir = process.argv[2]!;
mkdirSync(outDir, { recursive: true });
class ExitSignal { constructor(readonly code: number) {} }
async function run(args: string[]) {
  const script = Object.create(SchemaScript.prototype) as any;
  script.root = REAL; script.repoRoot = REAL; script.invocation = {};
  const out: string[] = [], err: string[] = [];
  const log = console.log, error = console.error, exit = process.exit;
  console.log = (...p: unknown[]) => { out.push(p.join(" ")); };
  console.error = (...p: unknown[]) => { err.push(p.join(" ")); };
  (process as any).exit = (c?: number) => { throw new ExitSignal(c ?? 0); };
  process.exitCode = 0;
  let code: number | undefined;
  try { await script.run(args); } catch (e) { if (e instanceof ExitSignal) code = e.code; else { err.push((e as Error).message); code = 1; } }
  finally { console.log = log; console.error = error; (process as any).exit = exit; }
  const exitCode = code ?? (typeof process.exitCode === "number" ? process.exitCode : 0);
  process.exitCode = 0;
  return { stdout: out, stderr: err, exitCode };
}
const result: Record<string, unknown> = {};
result["generate --check"] = await run(["generate", "--check"]);
result["check --report"] = await run(["check", "--report", `${outDir}/check-report.jsonl`]);
result["audit"] = await run(["audit", "--out", `${outDir}/audit`]);
writeFileSync(`${outDir}/ts-results.json`, JSON.stringify(result, null, 2) + "\n");
console.log(JSON.stringify(result, null, 2).slice(0, 3000));
