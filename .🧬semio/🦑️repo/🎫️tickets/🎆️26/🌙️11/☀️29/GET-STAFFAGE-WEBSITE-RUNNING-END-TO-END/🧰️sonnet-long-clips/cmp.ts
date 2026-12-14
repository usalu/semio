/** usage: bun cmp.ts <adapter 🟦️.ts> <scenario>… [--py <🐍️.py>] : subject against the TS oracle (or the python oracle) with numbers compared to 1e-6 */
import { execFileSync } from "node:child_process";
const args = process.argv.slice(2);
const pyAt = args.indexOf("--py");
const py = pyAt >= 0 ? args.splice(pyAt, 2)[1] : undefined;
const adapter: any = (await import(args[0]!)).default;
const scenarios = adapter.scenarios ?? adapter;
const diff = (a: any, b: any, path: string, out: string[]): void => {
  if (typeof a === "number" && typeof b === "number") { if (!(Math.abs(a - b) <= 1e-6)) out.push(`${path}: ${a} vs ${b}`); return; }
  if (a && b && typeof a === "object" && typeof b === "object") {
    const keys = new Set([...Object.keys(a), ...Object.keys(b)]);
    for (const k of keys) diff(a[k], b[k], `${path}/${k}`, out);
    return;
  }
  if (a !== b) out.push(`${path}: ${JSON.stringify(a)} vs ${JSON.stringify(b)}`);
};
let red = 0;
for (const name of args.slice(1)) {
  try {
    const own = JSON.parse(JSON.stringify((await scenarios[name].subject({})).projection));
    const ref = py === undefined ? JSON.parse(JSON.stringify((await scenarios[name].oracle({})).projection)) : JSON.parse(execFileSync("/Users/ueli/Documents/semio/.venv/bin/python", [process.env.PYORACLE!, py, name], { encoding: "utf8", maxBuffer: 1 << 28 }));
    const out: string[] = [];
    diff(own, ref, "", out);
    if (out.length) red++;
    console.log(name, out.length ? `DIFFERENT ${out.slice(0, 6).join(" | ")}` : "PASS");
  } catch (e) { red++; console.log(name, "FAIL", String((e as Error).stack).slice(0, 800)); }
}
process.exit(red ? 1 : 0);
