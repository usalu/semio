/** 🏭️ Render server: takes season previews and checks from a folder queue, one after the other, in one warm process under one capacity grant.
 *
 * Usage: server.ts <queue-folder> <name>. A job is `<time>-<id>.job` (JSON `{ kind: "preview"|"check"|"module", args, cwd, file? }`); the answer is `<…>.log` and then `<…>.exit`.
 * It ends after 60 jobs or as soon as a module of the engine changed, so that the loop around it starts the new code.
 */
import { execFileSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, renameSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
const ROOT = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage";
const [queue, name, mode] = process.argv.slice(2) as [string, string, string?];
const pressed = (): boolean => mode === "calm" && execFileSync("sysctl", ["-n", "kern.memorystatus_vm_pressure_level"], { encoding: "utf8" }).trim() !== "1";
const started = Date.now();
const watched = ["🔨️modules/🍂️season", "🔨️modules/🧮️evaluation", "🔨️modules/🎨️depiction", "🔨️modules/🧊️volume", "🔨️modules/🔺️polygon", "🧬️schema"].map((folder) => join(ROOT, folder));
const changed = (folder: string): boolean => readdirSync(folder, { withFileTypes: true }).some((entry) => (entry.isDirectory() ? changed(join(folder, entry.name)) : /\.(ts|json)$/u.test(entry.name) && statSync(join(folder, entry.name)).mtimeMs > started));
const { runSeasonPreview } = await import(join(ROOT, "🔨️modules/🍂️season/🖨️preview/🟦️.ts"));
const { runCheck } = await import(join(ROOT, "🔨️modules/🍂️season/🩺️check/🟦️.ts"));
console.log(`[${name}] ready`);
/** ⚖️ What a job costs, roughly: checks of the file rules are cheap, sheets cost their stages times the fineness of the scale; a job that already killed a server counts as the dearest. */
const costs = new Map<string, number>();
const costOf = (file: string): number => {
  const known = costs.get(file);
  if (known !== undefined) return known;
  const { kind, args } = JSON.parse(readFileSync(join(queue, file), "utf8")) as { kind: string; args: string[] };
  const at = (flag: string): string | undefined => (args.includes(flag) ? args[args.indexOf(flag) + 1] : undefined);
  const stages = at("--stages") === undefined || at("--stages") === "all" ? 8 : at("--stages")!.split(",").length * (at("--progress")?.split(",").length ?? 1);
  const cost = (existsSync(join(queue, file.replace(/job$/u, "again"))) ? 1000 : 0) + (kind === "check" ? (args.includes("--static") ? 1 : 40) : stages * (Number(at("--scale") ?? 50) <= 50 ? 1.5 : 0.7));
  costs.set(file, cost);
  return cost;
};
const pick = (): string | undefined => {
  const now = Date.now();
  const rank = (file: string): number => costOf(file) - (now - Number(file.split("-")[0])) / 30000;
  return readdirSync(queue).filter((file) => file.endsWith(".job")).sort((a, b) => rank(a) - rank(b))[0];
};
let jobs = 0;
while (jobs < 60 && !pressed()) {
  const next = pick();
  if (next === undefined) { if (watched.some(changed)) break; await new Promise((done) => setTimeout(done, 250)); continue; }
  if (watched.some(changed)) break;
  const base = join(queue, next.slice(0, -4));
  try { renameSync(join(queue, next), `${base}.${name}.run`); } catch { continue; }
  const lines: string[] = [];
  let code = 0;
  const from = performance.now();
  try {
    const job = JSON.parse(readFileSync(`${base}.${name}.run`, "utf8")) as { kind: string; args: string[]; cwd: string };
    process.chdir(job.cwd);
    if (job.kind === "preview") lines.push(...(await runSeasonPreview(job.args)));
    else code = (await runCheck(job.args, (line: string) => lines.push(line))) === 0 ? 0 : 1;
  } catch (error) { lines.push(String((error as Error).stack ?? error)); code = 2; }
  lines.push(`[${name}] ${((performance.now() - from) / 1000).toFixed(1)} s, ${Math.round(process.memoryUsage().rss / 2 ** 20)} MB`);
  console.log(next, lines.at(-1), readFileSync(`${base}.${name}.run`, "utf8").slice(0, 160).replace(/\n/gu, " "));
  writeFileSync(`${base}.log`, `${lines.join("\n")}\n`);
  writeFileSync(`${base}.exit`, String(code));
  renameSync(`${base}.${name}.run`, `${base}.done`);
  jobs += 1;
  (globalThis as { Bun?: { gc(force: boolean): void } }).Bun?.gc(true);
  if (process.memoryUsage().rss > 900 * 2 ** 20) break;
}
