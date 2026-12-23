/** 🔬️ Which guest call grows the linear memory: every export call of the component with its duration, the bytes and tags going in and out, and the memory before
 * and after. Prints the growth steps of at least 1 MiB in order and the sums per export. Usage: `bun probe-turns.ts rows` (10 columns). */
import { writeFileSync, mkdirSync } from "node:fs";
import { join } from "node:path";
import { editorId, inBrowser } from "../xlsx-user-grid.ts";
import { rowCells, workbook } from "../xlsx-user-workbook.ts";

const rows = Number(process.argv[2]);
process.exitCode = 1;
console.log(`[probe] turns ${rows * 10}: started`);
const out = join(import.meta.dir, `../🗑️generated/pane/turns-${rows * 10}`);
mkdirSync(out, { recursive: true });

/** 🩺️ Runs inside the component module: wraps each export so that it records itself. */
const wrapper = `
const __turns = (globalThis.__turns ??= []);
function __look(value, seen, depth) {
  if (value == null || depth > 6) return;
  if (ArrayBuffer.isView(value) || value instanceof ArrayBuffer) seen.bytes += value.byteLength;
  else if (typeof value === "string") seen.bytes += value.length;
  else if (Array.isArray(value)) { if (typeof value[0] === "number") seen.bytes += value.length; else for (const item of value.slice(0, 200)) __look(item, seen, depth + 1); }
  else if (typeof value === "object") for (const [key, item] of Object.entries(value)) { if (/^(tag|kind|type|job|command|action)$/.test(key) && typeof item === "string" && seen.tags.size < 6) seen.tags.add(item.slice(0, 40)); __look(item, seen, depth + 1); }
}
function __measured(name, call) {
  return async function (...args) {
    const given = { bytes: 0, tags: new Set() }; __look(args, given, 0);
    const before = memory0?.buffer.byteLength ?? 0, at = performance.now();
    let result, failed = false;
    try { return (result = await call.apply(this, args)); }
    catch (error) { failed = true; throw error; }
    finally {
      const got = { bytes: 0, tags: new Set() }; __look(result, got, 0);
      __turns.push({ name, at: Math.round(at), ms: Math.round(performance.now() - at), before, after: memory0?.buffer.byteLength ?? 0, in: given.bytes, out: got.bytes, tags: [...given.tags, "->", ...got.tags].join(" "), failed });
    }
  };
}
`;

await inBrowser(async (j) => {
  let wrapped: string[] = [];
  await j.page.route(/semio_hub_stdio_office_xlsx_prototype_component\.js/u, async (route) => {
    const response = await route.fetch();
    const source = await response.text();
    wrapped = [...source.matchAll(/^  async function ([A-Za-z0-9_$]+)\(([^)]*)\) \{$/gmu)].map((match) => match[1]!).filter((name) => !name.startsWith("_"));
    const anchor = /^.*codec100ReplayEnvelopes = WebAssembly\.promising\(.*$/mu;
    const body = source.replace(anchor, (line) => `${line}\n${wrapped.map((name) => `  ${name} = __measured(${JSON.stringify(name)}, ${name});`).join("\n")}`);
    await route.fulfill({ response, body: `${body}\n${wrapper}` });
  });
  await j.s.boot();
  const bytes = workbook([{ name: "Data", cells: rowCells(Array.from({ length: rows }, (_, row) => Array.from({ length: 10 }, (_, column) => row * 10 + column))) }]);
  await j.s.openViaPicker(bytes, "Turns.xlsx", 1, editorId);
  await j.grid("Data").waitFor({ timeout: 90_000 });
  await j.page.waitForTimeout(10_000);
  type Turn = { name: string; at: number; ms: number; before: number; after: number; in: number; out: number; tags: string; failed: boolean; worker?: number };
  const turns: Turn[] = [];
  let index = 0;
  for (const worker of j.page.workers()) {
    const held = await worker.evaluate(() => (globalThis as unknown as { __turns?: unknown[] }).__turns ?? []).catch(() => []);
    for (const turn of held as Turn[]) turns.push({ ...turn, worker: index });
    index += 1;
  }
  writeFileSync(join(out, "turns.json"), JSON.stringify(turns));
  if (turns.length > 0) process.exitCode = 0;
  const mib = (value: number) => (value / 1_048_576).toFixed(1);
  console.log(`[probe] wrapped ${wrapped.length} exports; ${turns.length} calls recorded`);
  for (const turn of turns.filter((turn) => turn.after - turn.before >= 1_048_576).sort((a, b) => a.at - b.at))
    console.log(`[probe] grow w${turn.worker} +${mib(turn.after - turn.before)} -> ${mib(turn.after)} MiB ${turn.name} [${turn.tags}] in=${turn.in} out=${turn.out} ${turn.ms}ms at ${turn.at}`);
  const sums = new Map<string, { calls: number; growth: number; in: number; out: number; ms: number }>();
  for (const turn of turns) {
    const held = sums.get(turn.name) ?? { calls: 0, growth: 0, in: 0, out: 0, ms: 0 };
    sums.set(turn.name, { calls: held.calls + 1, growth: held.growth + turn.after - turn.before, in: held.in + turn.in, out: held.out + turn.out, ms: held.ms + turn.ms });
  }
  for (const [name, sum] of [...sums].sort((a, b) => b[1].growth - a[1].growth)) console.log(`[probe] sum ${name}: calls ${sum.calls} growth ${mib(sum.growth)} MiB in ${sum.in} out ${sum.out} ${sum.ms}ms`);
})("en", `turns-${rows * 10}`, out).catch((error) => console.log(`[probe] stopped: ${String(error).slice(0, 300)}`));
