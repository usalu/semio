import {spawnSync} from "node:child_process";
import {copyFileSync, mkdtempSync, writeFileSync} from "node:fs";
import {dirname, join, relative, resolve} from "node:path";

const root = process.cwd();
const output = resolve(import.meta.dir, "🗑️generated");
const repo = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const {manifestClosureV1} = await import(resolve(repo, "⚡️caching/🦀️cargo/🧮️manifest-closure/🟦️.ts"));
const {closedWorkspaceV1, materializeClosedWorkspaceV1, ClosedWorkspaceRefusalV1} = await import(resolve(repo, "🏗️build/🦀️cargo-closure/🟦️.ts"));
const {cargoPreparationCompilerlessEnvironmentV1} = await import(resolve(repo, "🏗️build/🦀️cargo-closure/🔌️invocation/🟦️.ts"));
const component = "🌎️hub/🧩️compositions/🪺️nest/🧩️component/📦️packages/🦀️rust";
const workspace = closedWorkspaceV1({
  root, workspace: resolve("🌎️hub"),
  closure: manifestClosureV1(root, [component], {scope: "package", tests: "all"}),
});
writeFileSync(join(output, "probe-lock-seed.toml"), workspace.lock);
try {
  materializeClosedWorkspaceV1(workspace, mkdtempSync(join(output, "lock-")), manifest => {
    const result = spawnSync("repo", ["tools", "exec", "--light", "cargo", "--", "update", "--offline", "--workspace", "--manifest-path", relative(root, manifest)], {
      cwd: root, env: {...process.env, ...cargoPreparationCompilerlessEnvironmentV1, RUSTC: "rustc"},
      stdio: ["ignore", "ignore", "pipe"], encoding: "utf8",
    });
    if (result.status !== 0) throw Error(result.stderr || String(result.error));
    copyFileSync(join(dirname(manifest), "Cargo.lock"), join(output, "probe-lock-cargo.toml"));
  });
} catch (error) {
  if (!(error instanceof ClosedWorkspaceRefusalV1)) throw error;
  console.log(error.message);
}
