/** 🔍️ Compares a canonical release's sealed inputs with the known Lowpoly and admission owners. */
import { createHash } from "node:crypto";
import { join } from "node:path";

const [run, lowpoly, causal, derived, iso, lane, ...additional] = Bun.argv.slice(2);
if (!run || !/^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u.test(run) || !lane || !/^[a-z]$/u.test(lane)) throw new Error("Expected a release run and candidate lane");
const generated = join(import.meta.dir, "🗑️generated");
const repo = import.meta.dir.split("/.🧬semio/")[0]!;
const stage = join(repo, ".cache/f/runs", run);
const prior = await Bun.file(join(generated, "canonical-f07e28b-inputs.json")).json() as { result: { path: string }[] };
const paths = [...new Set([
  ...prior.result.map(row => row.path),
  lowpoly + "/✏️editor/🧰️kit/🧭️gumball/🦀️.rs",
  lowpoly + "/✏️editor/🎮️commands/🧲️transform/🦀️.rs",
  lowpoly + "/✏️editor/🎭️modes/✏️edit/🪟️windows/🌐️model/🦀️.rs",
  causal + "/📦️packages/🦀️rust/🦀️.rs",
  causal + "/transition-row-equivalence.rs",
  derived + "/🦀️.rs",
  derived + "/🔏️replay-probe/🦀️.rs",
  derived + "/🔏️replay-probe/transition-candidate.rs",
  iso + "/Cargo.toml",
  ...additional,
])];
const sha = async (path: string) => {
  const blob = Bun.file(path);
  return await blob.exists() ? createHash("sha256").update(await blob.bytes()).digest("hex") : null;
};
const wanted = new Map(await Promise.all(paths.map(async path => [path, await sha(join(repo, path))] as const)));
const until = Date.now() + 60 * 60 * 1000;
let root = "", digest = "";
while (!root) {
  const state = await Bun.file(join(stage, "run.json")).json() as { id: string; state: string };
  if (state.id !== run) throw new Error("Release identity changed");
  const stdout = await Bun.file(join(stage, "output.log")).text();
  const found = /^\[snapshot\] source root (.+) digest ([a-f0-9]{64})$/mu.exec(stdout);
  if (found) {
    [, root, digest] = found as unknown as [string, string, string];
    break;
  }
  if (state.state !== "running" || Date.now() > until) throw new Error("No sealed source root was reported by " + run);
  await Bun.sleep(4000);
}
const rows = await Promise.all(paths.map(async path => ({ path, wanted: wanted.get(path) ?? null, sealed: await sha(join(root, path)), live: await sha(join(repo, path)) })));
const drift = rows.filter(row => row.wanted === null || row.sealed !== row.wanted);
await Bun.write(join(generated, lane + "-sealed-inputs.json"), JSON.stringify({ run, root, digest, rows }, null, 2));
console.log(JSON.stringify({ run, root, digest, total: rows.length, matching: rows.length - drift.length, drift: drift.map(row => row.path) }));
if (drift.length) process.exitCode = 1;
