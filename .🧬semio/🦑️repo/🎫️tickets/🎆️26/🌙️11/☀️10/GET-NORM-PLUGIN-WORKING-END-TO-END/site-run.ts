/** 🎫️ site-run.ts <script> [args...]: runs a repo script of the site tree from the current folder with the root envelope its frozen entry point demands from a parent. @see ./site-build.sh */
import { spawn } from "node:child_process";
import { readdirSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";

const tree = process.env.SITE_TREE ?? join(homedir(), "norms-web");
const at = (path: string) => import(join(tree, path));
const { createScriptProcessEnvelope, readScriptPolicy, scriptProcessEnvironment } = await at("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
const { issueRepositoryScriptProvidersV1 } = await at("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🔌️providers/🟦️.ts");
const { createBuildBootstrapCapabilitiesV1 } = await at("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/📤️child/🟦️.ts");
const environment: NodeJS.ProcessEnv = { ...process.env, SEMIO_WORKSPACE_ROOT: tree };
issueRepositoryScriptProvidersV1(environment);
// 🧲️ The tree reads the live checkout's sealed Rust toolchain in place (the repo's read-only adoption) instead of provisioning one offline.
const store = join(import.meta.dir, "../../../../../../..", ".cache/b/t/m");
const [generation] = readdirSync(join(store, "r"));
const [toolchain] = readdirSync(join(store, "r", generation!, "toolchains"));
const { adoptRustToolchainReadOnlyV1, adoptedRustCompilerDigestV1 } = await at("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🦀️rustup/🧰️adoption/🟦️.ts");
const directory = join(store, "r", generation!, "toolchains", toolchain!);
const adopted = adoptRustToolchainReadOnlyV1(tree, { storeRoot: store, directory, identity: "pending" });
adoptRustToolchainReadOnlyV1(tree, { storeRoot: store, directory, identity: adoptedRustCompilerDigestV1(adopted) });
environment.SEMIO_ADOPTED_RUST_TOOLCHAIN = process.env.SEMIO_ADOPTED_RUST_TOOLCHAIN;
const envelope = createScriptProcessEnvelope(readScriptPolicy({ version: 1, owner: "site-run", maximumElapsedMilliseconds: 0 }), await createBuildBootstrapCapabilitiesV1(tree, ["run", "site:norms"], environment), Date.now());
const child = spawn(process.execPath, process.argv.slice(2), { stdio: "inherit", env: scriptProcessEnvironment(envelope, environment) as NodeJS.ProcessEnv });
for (const signal of ["SIGINT", "SIGTERM"] as const) process.on(signal, () => child.kill(signal));
child.on("exit", (code, signal) => process.exit(code ?? (signal ? 1 : 0)));
