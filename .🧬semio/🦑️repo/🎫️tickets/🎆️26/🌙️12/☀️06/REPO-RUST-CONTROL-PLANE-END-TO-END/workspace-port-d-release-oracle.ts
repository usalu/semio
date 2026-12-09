/** 🚀️ Oracle: runs the retired TypeScript `publish`, `components` and `release` fronts with `runCmd` recorded so the Rust plans are checked against them. */
import { mock } from "bun:test";
const LIBRARY = "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const calls: { command: string; arguments: string[]; directory: string | null }[] = [];
mock.module(`${LIBRARY}/🏃️process/🟦️.ts`, () => ({
  runCmd: (command: string, args: string[], options: { cwd?: string }) => { calls.push({ command, arguments: args, directory: options.cwd ?? null }); },
  orchestratorBudgetOpts: () => ({}),
}));
const { PublishScript, ComponentsScript, ReleaseScript } = await import(`${LIBRARY}/🎛️commands/🚀️release/🟦️.ts`);
const root = "/ROOT";
const rows: unknown[] = [];
const make = (Class: any) => { const script = Object.create(Class.prototype); script.root = root; script.repoRoot = root; return script; };
for (const segments of [[], ["os-hub"], ["os-mcp"], ["nope"], ["os-hub", "extra"], ["--dry-run"], ["OS-HUB"]]) {
  calls.length = 0;
  const errors: string[] = [];
  const error = console.error, exit = process.exit;
  console.error = (line: string) => errors.push(line);
  (process as any).exit = (code: number) => { throw Object.assign(new Error("exit"), { code }); };
  let status = 0;
  try { make(PublishScript).run(segments); } catch (failure: any) { status = failure.code ?? 1; }
  console.error = error; process.exit = exit;
  rows.push({ command: "publish", segments, status, stderr: errors, calls: calls.map((call) => ({ ...call, directory: call.directory === root ? "{root}" : call.directory })) });
}
for (const segments of [[], ["x"], ["describe", "raster", "--facet", "invalid"], ["iterate"], ["iterate", "--snapshot-sources"], ["iterate", "draw", "--source-snapshot"], ["--all"]]) {
  let message: string | null = null;
  try { await make(ComponentsScript).run(segments); } catch (failure: any) { message = failure.message; }
  rows.push({ command: "components", segments, message });
}
for (const segments of [["x"], ["--fresh"]]) {
  let message: string | null = null;
  try { await make(ReleaseScript).run(segments); } catch (failure: any) { message = failure.message; }
  rows.push({ command: "release", segments, message });
}
console.log(JSON.stringify(rows, null, 2));
