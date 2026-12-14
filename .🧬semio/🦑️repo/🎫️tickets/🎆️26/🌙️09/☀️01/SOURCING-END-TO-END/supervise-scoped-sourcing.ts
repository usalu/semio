import { strict as assert } from "node:assert";
import { readFile } from "node:fs/promises";
import { existsSync } from "node:fs";
import { isAbsolute, join } from "node:path";
import { keeperJsonV1 } from "./sourcing-source-keeper-admission.ts";
const { runOwnedCommand } = await import(join(process.cwd(), "🧰️framework/🔨️modules/🏃️process/🎛️owned-execution/🟦️.ts"));
const [attempt, ...extra] = process.argv.slice(2);
assert.ok(attempt && /^[a-z0-9][a-z0-9-]{0,47}$/.test(attempt) && extra.length === 0);
const directory = process.env.SOURCING_PRODUCTS_DIRECTORY;
assert.ok(directory && isAbsolute(directory), "Products directory required");
const out = join(import.meta.dir, "🗑️generated", attempt);
assert.ok(!existsSync(out), "Fresh attempt directory required");
const heavyStop = new AbortController(), keeperStop = new AbortController(), released = new AbortController();
const stop = () => { released.abort(); heavyStop.abort(); keeperStop.abort(); };
process.once("SIGINT", stop); process.once("SIGTERM", stop);
const run = async (label: string, args: string[], signal: AbortSignal, env: NodeJS.ProcessEnv) => {
  try {
    await runOwnedCommand("repo", args, process.cwd(), label, 0, { env, signal, input: "", output: { maximumBytes: 100_000_000, maximumLines: 1_000_000, stream: true }, outputConsumer: (bytes: Uint8Array) => { process.stdout.write(bytes); } });
    return { ok: true };
  } catch (error) { return { ok: false, error: String(error) }; }
};
let heavyDone = false;
const heavy = run("scoped-sourcing-capacity", ["capacity", "run", "--memory=3840", "--cpu=1", "--", "repo", "tools", "exec", "--light", "bun", "--", join(import.meta.dir, "launch-scoped-sourcing-acceptance.ts"), attempt], heavyStop.signal, { ...process.env, SOURCING_KEEPER_OWNER_DIR: out }).then(result => { heavyDone = true; return result; });
let keeper: Promise<{ok:boolean;error?:string}> | undefined;
try {
  let signal: { ownerPid: number; managed: string; sourceCutDigest: string; ingressSha256: string } | undefined;
  while (!heavyDone && !released.signal.aborted && !signal) {
    signal = await keeperJsonV1(join(out, "source-ready.json"));
    if (!signal) await Bun.sleep(200);
  }
  if (!signal) { const result = await heavy; if (!result.ok) throw new Error(result.error); throw new Error("Owner ended without source readiness"); }
  assert.equal(Number((await readFile(join(out, "owner.pid"), "utf8")).trim()), signal.ownerPid);
  assert.match(signal.managed, /^managed-[0-9]+$/u);
  assert.match(signal.sourceCutDigest, /^[a-f0-9]{64}$/u);
  assert.match(signal.ingressSha256, /^[a-f0-9]{64}$/u);
  const ready = JSON.parse(await readFile(join(import.meta.dir, "🗑️generated", signal.managed, "ready.json"), "utf8"));
  assert.equal(ready.sourceCutDigest, signal.sourceCutDigest);
  assert.equal(ready.ingressSha256, signal.ingressSha256);
  keeper = run("scoped-sourcing-keeper", ["tools", "exec", "--light", "bun", "--", join(import.meta.dir, "sourcing-source-keeper.ts"), out], keeperStop.signal, { ...process.env, SEMIO_MACHINE_STATE_DIRECTORY: directory, SEMIO_MACHINE_STATE_SCOPE: "products" });
  const first = await Promise.race([heavy.then(result => ({ kind: "heavy" as const, result })), keeper.then(result => ({ kind: "keeper" as const, result }))]);
  if (first.kind === "keeper") throw new Error(`Keeper ended before handoff: ${first.result.error ?? "unexpected exit"}`);
  if (!first.result.ok) throw new Error(first.result.error);
  const result = JSON.parse(await readFile(join(out, "results.json"), "utf8"));
  assert.equal(result.result, 0);
  console.log(`[scoped-supervisor] acceptance complete; holding ${signal.sourceCutDigest} until signal`);
  await Promise.race([keeper.then(value => { throw new Error(`Keeper ended before release: ${value.error ?? "unexpected exit"}`); }), new Promise<void>(resolve => { if (released.signal.aborted) resolve(); else released.signal.addEventListener("abort", () => resolve(), { once: true }); })]);
} finally {
  heavyStop.abort(); keeperStop.abort();
  await heavy; if (keeper) await keeper;
  process.removeListener("SIGINT", stop); process.removeListener("SIGTERM", stop);
}
