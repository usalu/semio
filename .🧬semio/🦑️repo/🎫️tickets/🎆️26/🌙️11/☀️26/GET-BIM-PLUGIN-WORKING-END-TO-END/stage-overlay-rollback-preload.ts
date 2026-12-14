import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { plugin } from "bun";

const stageModule = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run";
const abandoned = process.env.SEMIO_STAGE_ROLLBACK_PROBE?.startsWith("abandoned-") ?? false;
const revision = process.env.SEMIO_STAGE_ROLLBACK_PROBE === "abandoned-green" ? "xf" : "xd";
const targets = new Map([
  [resolve(stageModule, "🟦️.ts"), ["f3a0bcbad41fcdddad8fdbab97dfccc1c07b2c98f29a27079a4d1f26c9743402", "d9787a574eaf209988309e6631fd2b0c5d286634cba6d89c291737c8429f4af1", "18946649f4ef27e2df7cf6b07ded5262b3d1a5e1a09f6069b4ee5de5a8d764bd"]],
  [resolve(stageModule, "🧪️tests", "🟦️.ts"), ["33eb816ed76e07ce4b0e153174f39ce5a91831de7b3feb3d5eff3662780ea2ae", "853b2d002d3ed3dc5eccbdc630e4df8cb96bbf496621d8e1655b08042f73a504"]],
]);
const mode = process.env.SEMIO_STAGE_ROLLBACK_PROBE;
if (!["red", "green", "abandoned-red", "abandoned-green"].includes(mode ?? "")) throw Error("Select an exact stage rollback probe");

plugin({
  name: "exact-stage-rollback",
  setup(builder) {
    builder.onLoad({ filter: /stage-run[\\/](?:🧪️tests[\\/])?🟦️\.ts$/u }, ({ path }) => {
      const expected = targets.get(path);
      if (!expected) return;
      const isTest = expected.length === 2;
      const staged = isTest || mode === "green" || abandoned;
      const file = staged
        ? join(import.meta.dir, "🗑️generated", revision, "tree", stageModule, ...(isTest ? ["🧪️tests"] : []), "🟦️.ts")
        : path;
      const contents = readFileSync(file, "utf8");
      const digest = createHash("sha256").update(contents).digest("hex");
      if (digest !== (expected[(revision === "xf" ? 1 : 0) + (staged && !isTest ? 1 : 0)])) throw Error("Stage evidence drift: " + file);
      return { contents, loader: "ts" };
    });
  },
});
