/** 🔎️ Type-checks every module that the lowpoly page of a source folder loads with the native TypeScript compiler, bounded in memory (measured peak 3.27 GB, declare 3584 MB; see stage-types.sh), so mismatched halves of a change show up before a bundle. Usage: `bun stage-types.ts <root folder> [<report.json>]`
 * @see https://github.com/microsoft/typescript-go */
import { existsSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, relative, resolve } from "node:path";

const root = resolve(process.argv[2] ?? ".");
const dev = "🧰️framework/🛍️products/💻️os/🔨️modules";
const contribution = await Bun.file(join(root, "✏️s/🧑‍💻dev/🎭️variants/💠️lowpoly/🧬️schema/🔣️.json")).json() as { browserEntry: string; releaseViteConfig: string };
const files = [contribution.browserEntry, contribution.releaseViteConfig, `${dev}/🧑‍💻dev/🖥️renderer/⚛️react.ts`, `${dev}/🏪️store/👷️worker/🟦️.ts`].map(path => join(root, path)).filter(existsSync);
const types = readdirSync(join(root, "node_modules/@types")).filter(name => !name.startsWith(".")).sort();
const config = join(tmpdir(), `stage-types-${process.pid}.json`);
await Bun.write(config, JSON.stringify({ extends: join(root, "tsconfig.json"), compilerOptions: { noEmit: true, skipLibCheck: true, incremental: false, composite: false, types, typeRoots: [join(root, "node_modules/@types")] }, include: [], files }));
const compiler = join(root, "node_modules/@typescript/typescript-darwin-arm64/lib/tsc");
const run = Bun.spawnSync([compiler, "-p", config, "--singleThreaded", "--checkers", "1", "--pretty", "false"], { cwd: root, env: { ...process.env, GOMAXPROCS: "2", GOMEMLIMIT: "1GiB", GOGC: "25" } });
process.on("exit", () => rmSync(config, { force: true }));
const rows: { file: string; line: number; code: number; text: string }[] = [];
for (const line of run.stdout.toString().split("\n")) {
  const match = /^(.+?)\((\d+),\d+\): error TS(\d+): (.*)$/u.exec(line);
  if (match) rows.push({ file: relative(root, resolve(root, match[1]!)), line: Number(match[2]), code: Number(match[3]), text: match[4]!.slice(0, 300) });
  else if (rows.length > 0 && /^\s/u.test(line)) rows[rows.length - 1]!.text += ` ${line.trim()}`.slice(0, 200);
}
if (process.argv[3]) writeFileSync(process.argv[3], JSON.stringify(rows, null, 1));
for (const row of rows.slice(0, Number(process.env.SHOW ?? 60))) console.log(`${row.file.slice(-100)}:${row.line} TS${row.code} ${row.text.slice(0, 220)}`);
console.log(JSON.stringify({ errors: rows.length, files: new Set(rows.map(row => row.file)).size, compilerExit: run.exitCode }));
process.exitCode = Number(rows.length > 0 || (run.exitCode !== 0 && rows.length === 0));
