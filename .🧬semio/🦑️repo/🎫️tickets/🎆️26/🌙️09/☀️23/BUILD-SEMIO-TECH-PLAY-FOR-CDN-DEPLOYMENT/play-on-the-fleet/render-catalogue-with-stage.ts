import { mock } from "bun:test";
import * as live from "node:fs";
import { homedir } from "node:os";
import { basename, dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const real = { ...live };

/** 📇️ Renders the plug-in catalogue as if one stage were live, without a copy: this process reads the stage's files in place of the checkout's, sees its new ones in listings and not the ones it deletes. Imports of code still come from the checkout. Writes only into the scratch folder. Usage: bun render-catalogue-with-stage.ts <stage name> <scratch folder> */
const root = resolve(import.meta.dir, "../../../../../../../.."), stage = join(homedir(), ".local/share/semio", process.argv[2]!), plan = JSON.parse(real.readFileSync(join(stage, "stage.json"), "utf8")) as { bases: Record<string, unknown>; deletes: string[] };
const gone = new Set(plan.deletes.map(path => join(root, path))), laid = new Map(Object.keys(plan.bases).filter(path => !gone.has(join(root, path)) && real.existsSync(join(stage, "tree", path))).map(path => [join(root, path), join(stage, "tree", path)]));
const served = new Set<string>(), folders = new Map<string, string>();
for (const [path, other] of laid) for (let folder = dirname(path), from = dirname(other); folder !== root && !real.existsSync(folder); folder = dirname(folder), from = dirname(from)) folders.set(folder, from);
const below = (folder: string): boolean => [...gone].some(path => path.startsWith(`${folder}/`)) && ![...laid.keys()].some(path => path.startsWith(`${folder}/`));
const place = (path: unknown): unknown => { if (typeof path !== "string" && !(path instanceof URL)) return path; const full = resolve(path instanceof URL ? fileURLToPath(path) : path); if (gone.has(full) || below(full)) return `${full}.deleted-by-the-stage`; const other = laid.get(full) ?? folders.get(full); if (other) served.add(full); return other ?? path; };
const view: Record<string, unknown> = { ...real };
for (const name of ["readFileSync", "existsSync", "statSync", "lstatSync", "openSync", "realpathSync"] as const) { const call = real[name] as (...rest: unknown[]) => unknown; view[name] = (path: unknown, ...rest: unknown[]) => call(place(path), ...rest); }
view.readdirSync = (path: unknown, ...rest: unknown[]) => {
  const full = typeof path === "string" ? resolve(path) : "", rows = (real.readdirSync as (...all: unknown[]) => (string | live.Dirent)[])(place(path), ...rest), name = (row: string | live.Dirent): string => typeof row === "string" ? row : row.name;
  const added = [...folders].filter(([folder]) => dirname(folder) === full);
  return [...rows.filter(row => !gone.has(join(full, name(row))) && !below(join(full, name(row)))), ...added.flatMap(([, from]) => (real.readdirSync as (...all: unknown[]) => (string | live.Dirent)[])(dirname(from), ...rest).filter(row => name(row) === basename(from)))];
};
view.default = view;
mock.module("node:fs", () => view);
process.argv[2] = process.argv[3]!;
try { await import("./render-catalogue.ts"); } finally { console.log(`stage files read: ${served.size} of ${laid.size}`); }
