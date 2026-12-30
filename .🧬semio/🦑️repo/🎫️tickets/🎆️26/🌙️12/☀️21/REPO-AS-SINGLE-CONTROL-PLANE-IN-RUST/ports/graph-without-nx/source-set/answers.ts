/** 🧾️ Writes what `cargoSourceSetV1` answers for every tracked crate, for the Rust route to be compared with: `bun answers.ts <workspace> <out.jsonl>`. */
import { spawnSync } from "node:child_process";
import { appendFileSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";

const [workspace, out] = process.argv.slice(2) as [string, string];
const inference = await import(join(workspace, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🟨️.mjs"));
await inference.libraryBootstrap;
const listed = spawnSync("git", ["-c", "core.quotepath=off", "ls-files", "-z", "--", "*Cargo.toml"], { cwd: workspace, encoding: "utf8", maxBuffer: 1 << 26 });
const roots = listed.stdout.split("\0").filter((path) => path.endsWith("/Cargo.toml") && !path.startsWith(".🧬semio/")).filter((path) => { try { return /^\[package\]/mu.test(readFileSync(join(workspace, path), "utf8")); } catch { return false; } }).map(dirname);
writeFileSync(out, "");
let refused = 0, answered = 0;
for (const root of roots) {
  const facts = new Map();
  for (const [tests, compiled] of [[true, false], [false, false]] as const) {
    try {
      const set = inference.cacheInternals.cargoSourceSetV1(root, workspace, facts, tests, compiled);
      appendFileSync(out, JSON.stringify({ tests, compiled, set }) + "\n");
      answered++;
      if (!set.resolved) refused++;
    } catch (error) { console.log("threw", root, String((error as Error).message).slice(0, 200)); }
  }
}
console.log({ crates: roots.length, answered, refused });
