/** 🧰️ Runs the normal native Cargo check router under a workspace-issued invocation. */
import { ScriptRouter } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { runWorkspaceScriptMain } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🚨️policy/🧭️entrypoints/🟦️.ts";
import { NativeScript } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/🟦️.ts";

const manifest = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/📦️packages/🦀️rust/Cargo.toml";
const workspace = process.cwd();
await runWorkspaceScriptMain(new ScriptRouter(workspace, workspace).register("native", NativeScript), {
  argv: ["native", "cargo", "check", "--manifest", manifest, "--lib", "--target", "wasm32-wasip2", "--profile", "prototype", "--jobs", "1"],
});
