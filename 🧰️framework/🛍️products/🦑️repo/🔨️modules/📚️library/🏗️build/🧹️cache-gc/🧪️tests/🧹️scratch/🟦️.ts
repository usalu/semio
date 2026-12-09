/** 🧹️ Subject adapter of the scratch case: the cache collector collects the declared scratch area of a workspace of pid-named directories, and the scratch module creates its directory in the home the ledger declares.
 * @see ./🥒️.feature
 * @see ./🐍️.py
 * @see ../../../../../../../../🔨️modules/🏃️process/🧹️scratch/🧪️tests/🟦️.ts
 */
import { mkdirSync, mkdtempSync, readdirSync, rmSync, utimesSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join, relative } from "node:path";
import { type AdapterContext, defineTestAdapter } from "@semio-tech/framework/test/adapter";
import scratchProtocol from "../../../../../../../../🔨️modules/🏃️process/🧹️scratch/🔣️.json" with { type: "json" };
import { createScratchDirectoryV1, removeScratchDirectoryV1, scratchHomeV1 } from "../../../../../../../../🔨️modules/🏃️process/🧹️scratch/🟦️.ts";
import { cacheLedgerV1 } from "../../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts";
import { cacheRunnerPortsV1, collectCacheV1 } from "../../🏃️runner/🟦️.ts";

const VECTORS = "shared://🧹️scratch/🔣️.json";

type Vectors = { readonly livePids: readonly number[]; readonly entries: readonly { readonly name: string; readonly bytes: number; readonly ageMs: number; readonly expect: "removed" | "kept" }[] };

const vectors = (ctx: AdapterContext): Vectors => JSON.parse(new TextDecoder().decode(ctx.inputBytes(VECTORS))) as Vectors;
const ledger = cacheLedgerV1();
const area = ledger.areas.find((row) => row.id === scratchProtocol.area)!;
const output = () => ({ write: (_line: string) => {}, language: "en" as const });

async function sweep(ctx: AdapterContext): Promise<{ before: string[]; planned: string[]; afterDry: string[]; removed: string[]; after: string[] }> {
  const document = vectors(ctx), live = new Set(document.livePids), now = Date.now();
  const workspace = join(ctx.workDir, ctx.scenario.id), base = join(workspace, scratchProtocol.root, scratchProtocol.directory);
  rmSync(workspace, { recursive: true, force: true });
  mkdirSync(base, { recursive: true });
  for (const entry of document.entries) {
    const directory = join(base, entry.name), file = join(directory, "payload.bin"), time = (now - entry.ageMs) / 1000;
    mkdirSync(directory, { recursive: true });
    writeFileSync(file, "x".repeat(entry.bytes));
    utimesSync(file, time, time);
    utimesSync(directory, time, time);
  }
  const ports = cacheRunnerPortsV1({ signal: new AbortController().signal, now: () => now, progress: async () => {}, exclusive: async () => ({ release: () => {} }), alive: (pid) => live.has(pid) });
  const before = readdirSync(base).sort();
  const dry = await collectCacheV1(workspace, ledger, { dryRun: true, only: new Set([area.id]) }, ports, output(), undefined as never);
  const afterDry = readdirSync(base).sort();
  const real = await collectCacheV1(workspace, ledger, { dryRun: false, only: new Set([area.id]) }, ports, output(), undefined as never);
  if (real.failed.length > 0) throw new Error(`the collector failed on ${JSON.stringify(real.failed)}`);
  const after = readdirSync(base).sort();
  return { before, planned: dry.removed.map((row) => row.name).sort(), afterDry, removed: before.filter((name) => !after.includes(name)), after };
}

function home(): unknown {
  const root = mkdtempSync(join(tmpdir(), "cgc-home-"));
  try {
    writeFileSync(join(root, "📋️project.json"), "{}");
    writeFileSync(join(root, "package.json"), "{}");
    const directory = createScratchDirectoryV1("sweep", { root });
    const projection = { area: { root: area.root, kind: area.kind, directory: area.directory, custody: area.collect!.custody, units: area.collect!.units }, protocol: { root: scratchProtocol.root, directory: scratchProtocol.directory, units: scratchProtocol.units }, ledgerRoot: ledger.roots.native.directory, inHome: relative(root, dirname(directory)).split("\\").join("/"), matchesUnits: new RegExp(area.collect!.units!, "u").test(basename(directory)) };
    removeScratchDirectoryV1(directory);
    const homeAfterRemoval = relative(root, scratchHomeV1({ root })).split("\\").join("/");
    const declared = [area.root === "native", area.kind === "tree", area.collect!.custody === "pid", area.collect!.units === scratchProtocol.units, area.directory === scratchProtocol.directory, ledger.roots.native.directory === scratchProtocol.root, projection.inHome === `${scratchProtocol.root}/${scratchProtocol.directory}`, homeAfterRemoval === projection.inHome, projection.matchesUnits];
    if (declared.includes(false)) throw new Error(`the scratch module and the ledger disagree: ${JSON.stringify(declared)}`);
    return { ...projection, homeAfterRemoval };
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "dead-owners-old-scratch-goes": { subject: async (ctx) => { const run = await sweep(ctx); return { projection: { removed: run.removed, planned: run.planned } }; } },
    "live-owners-scratch-stays": { subject: async (ctx) => { const run = await sweep(ctx); return { projection: { kept: run.after } }; } },
    "dry-run-removes-nothing": { subject: async (ctx) => { const run = await sweep(ctx); return { projection: { planned: run.planned, remainingAfterDryRun: run.afterDry, before: run.before } }; } },
    "home-and-unit-pattern-are-declared-once": { subject: () => ({ projection: home() }) },
  },
});
