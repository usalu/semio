/** 🏃️ The whole browser run in its order: the core journeys in the Transitional editor in English, the speed part in English, the core journeys and the speed part in
 * German, the Strict journeys, then the pictures. Each phase writes its own directory; a failing phase does not stop the next.
 * Usage: `bun xlsx-run-all.ts [--url=http://127.0.0.1:6272/] [--phase=name] [--from=phase]`, with a served pane. Speed comes last: run it alone on an idle host.
 * @see ./xlsx-feature-run.ts */
import { spawnSync } from "node:child_process";
import { join } from "node:path";

const pictures = ["picture", "photo-reduced", "picture-drop", "picture-paste", "picture-replace", "picture-tiff", "picture-limit", "picture-shared"];
/** 🔁️ The journeys that failed or were not reached in the first run, to be seen first. */
const open = ["routes", "multi-area", "sort-filter", "chart-edit", "protection", "accessibility", "touch", "macros", "csv", "status-zoom", "rules", "structure", "chain", "arrays", "keyboard", "localized", "paste-html", "cut", "bulk", "transpose", "names", "sheets", "print", "pivot", "styles", "tables", "formula-entry"];
const rest = ["sheet-tabs", "pdf", "chart", "shapes", "sparklines", "roundtrip", "typing", "formula-bar", "today", "formats", "layout", "selection", "fill", "history", "find", "notes", "viewer", "large", "screen"];
const phases: readonly (readonly [string, readonly string[]])[] = [
  ["open-en", ["en", "--no-speed", `--only=${open.join(",")}`]],
  ["speed-en", ["en", "--speed-only"]],
  ["core-de", ["de", "--no-speed", `--only=${[...open, ...rest].join(",")}`]],
  ["strict", ["en", "de", "--no-speed", "--only=strict-core"]],
  ["pictures", ["en", "de", "--no-speed", `--only=${pictures.join(",")}`]],
];

const args = process.argv.slice(2);
const option = (name: string) => args.find((arg) => arg.startsWith(`--${name}=`))?.slice(name.length + 3);
const from = Math.max(0, phases.findIndex(([name]) => name === option("from")));
const url = option("url") ?? "http://127.0.0.1:6272/";
let failed = 0;
const chosen = option("phase");
for (const [name, phase] of phases.slice(from).filter(([name]) => chosen === undefined || name === chosen)) {
  console.log(`[run] ${new Date().toISOString()} ${name}`);
  const run = spawnSync(process.execPath, [join(import.meta.dir, "xlsx-feature-run.ts"), ...phase, `--url=${url}`, `--out=${name}`], { stdio: "inherit", timeout: 3 * 60 * 60_000 });
  if (run.status !== 0) failed += 1;
  console.log(`[run] ${new Date().toISOString()} ${name} ended with ${run.status ?? run.signal}; table in 🗑️generated/feature-run/${name}/table.md`);
}
process.exitCode = failed === 0 ? 0 : 1;
