import { mock } from "bun:test";
import * as live from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

/** 🗄️ Says which files the two stdio preparations would write today, without writing: every write of this process is kept in memory and compared with the checkout. With a laid source folder as argument it writes the differing ones there, never into the checkout, and only when both preparations ended well. */
const root = resolve(import.meta.dir, "../../../../../../../.."), hub = join(root, "🌎️hub/🧩️compositions/🗄️stdio"), real = { ...live }, kept = new Map<string, Buffer>(), refused: string[] = [];
let failed = false;
const place = (path: unknown): string => resolve(path instanceof URL ? fileURLToPath(path) : String(path)), view: Record<string, unknown> = { ...real };
view.writeFileSync = (path: unknown, data: string | Uint8Array) => { kept.set(place(path), Buffer.from(data as string)); };
view.mkdirSync = () => undefined;
view.renameSync = (from: unknown, to: unknown) => { const data = kept.get(place(from)); if (!data) throw Error("rename of a file this run did not write"); kept.set(place(to), data); kept.delete(place(from)); };
for (const name of ["rmSync", "unlinkSync", "rmdirSync", "appendFileSync", "copyFileSync", "cpSync", "symlinkSync", "chmodSync", "truncateSync"]) view[name] = (path: unknown) => { if (!kept.delete(place(path))) refused.push(`${name} ${place(path).slice(root.length + 1)}`); };
view.readFileSync = (path: unknown, options?: unknown) => { const data = typeof path === "number" ? undefined : kept.get(place(path)); return data ? (options ? data.toString(typeof options === "string" ? options as BufferEncoding : (options as { encoding?: BufferEncoding }).encoding ?? undefined) : data) : (real.readFileSync as (...rest: unknown[]) => unknown)(path, options); };
view.existsSync = (path: unknown) => kept.has(place(path)) || real.existsSync(path as string);
view.default = view;
mock.module("node:fs", () => view);
const { prepareStdioComposition, prepareStdioCatalogDefinition } = await import(join(hub, "🧩️composition/🟦️.ts"));
for (const [name, run] of [["composition", () => prepareStdioComposition(root, hub, undefined, "stdio-cad")], ["catalog definition", () => prepareStdioCatalogDefinition(root, hub, { validateComposition: true })]] as const) {
  try { console.log(`${name} | done ${JSON.stringify(run())}`); } catch (error) { failed = true; console.log(`${name} | FAILED ${String((error as Error).message).split("\n")[0]!.slice(0, 300)}`); }
}
const rows = [...kept].map(([path, data]) => ({ path: path.slice(hub.length + 1), state: !real.existsSync(path) ? "new" : real.readFileSync(path).equals(data) ? "same" : "changed" })), wanted = rows.filter(row => row.state !== "same");
console.log(`written in memory ${rows.length}, differing ${wanted.length}, other changes asked for ${refused.length}`);
for (const row of wanted.slice(0, 30)) console.log(` ${row.state} | ${row.path}`);
for (const row of refused.slice(0, 5)) console.log(` asked | ${row}`);
const target = process.argv[2] === undefined ? undefined : resolve(process.argv[2]);
if (target !== undefined) {
  if (failed || refused.length > 0) throw Error("nothing written: a preparation failed or asked for another change");
  if (target === root || target.startsWith(`${root}/`) || !real.existsSync(join(target, "🌎️hub/Cargo.toml"))) throw Error(`no laid source folder: ${target}`);
  const files = [...kept].filter(([path]) => wanted.some(row => join(hub, row.path) === path));
  if (files.some(([path]) => !path.startsWith(`${hub}/`))) throw Error("nothing written: a file outside the composition");
  for (const [path, data] of files) { const place = join(target, path.slice(root.length + 1)); real.mkdirSync(dirname(place), { recursive: true }); real.rmSync(place, { force: true }); real.writeFileSync(place, data); }
  console.log(`${files.length} files written into ${target}`);
}
