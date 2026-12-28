/** 🏗️ Builds an isolated Pages candidate from the installed CAD and extension modules. */
import { existsSync, mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const root = process.cwd();
const [modulesArg, candidateArg] = process.argv.slice(2);
if (!modulesArg || !candidateArg) throw Error("Provide the installed browser instance and a new private candidate directory");
const instance = resolve(modulesArg), candidate = resolve(candidateArg), stage = candidate + "-raw";
if (existsSync(candidate) || existsSync(stage) || !existsSync(join(instance, "modules/📐️cad/🌉️bridge.js"))) {
  throw Error("The browser instance must contain CAD and both candidate output directories must be new");
}
const generated = resolve(here, "../🗑️generated");
mkdirSync(generated, { recursive: true });
const inputs = mkdtempSync(join(generated, "candidate-"));
const capture = join(inputs, "catalogue");
const session = join(inputs, "session");
const osDev = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript");
const env = {
  ...process.env, SEMIO_LANGUAGE: process.env.SEMIO_LANGUAGE ?? "en", SEMIO_BUILD_MODE: "prototype",
  BOOT_LIVE_ROOT: root, BOOT_SOURCE_ROOT: root, BOOT_INSTANCE: instance, BOOT_CATALOG_CAPTURE: capture,
  SITE_STAGE: stage, SITE_SESSION: session, SITE_TARGET: candidate, SITE_WITHOUT: "graph,spatial-session", SITE_MINIFY: "0",
};

async function run(command: string[], label: string, cwd = root, environment = env): Promise<void> {
  const child = Bun.spawn(command, { cwd, env: environment, stdin: "ignore", stdout: "inherit", stderr: "inherit" });
  if (await child.exited !== 0) throw Error(label + " failed");
}

const boot = join(here, "boot-live.ts"), publisher = join(here, "publish-site.ts");
await run([process.execPath, boot, "private-catalog", capture], "CAD catalogue capture");
await run([process.execPath, publisher, "session"], "CAD session projection");

const settings = Bun.spawn([process.execPath, boot, "serve-environment"], { cwd: root, env, stdout: "pipe", stderr: "inherit" });
const pairs = (await new Response(settings.stdout).text()).split("\0").filter(Boolean);
const serve = Object.fromEntries(pairs.map(item => {
  const split = item.indexOf("=");
  return [item.slice(0, split), item.slice(split + 1)];
}));
if (await settings.exited !== 0 || serve.SEMIO_DEV_SERVE_INSTANCE_ROOT !== instance) throw Error("CAD browser activation environment is incomplete");
const vite = join(root, "node_modules/vite");
await run(["repo", "tools", "exec", "--light", "node", "--", "--max-old-space-size=2400", "--experimental-transform-types",
  "--import", join(here, "node-vite-json.mjs"), join(vite, "bin/vite.js"), "build", "--config",
  join(here, "publish-site.vite.mts"), "--configLoader", "native", "--mode", "prototype", "--logLevel", "warn"],
  "CAD renderer bundle", osDev, { ...env, ...serve, SEMIO_PLUGIN_CATALOG: join(capture, "✏️s/🧑‍💻dev/🧩️catalog/🤖️generated") });
await run([process.execPath, join(here, "minify-vite-assets.mjs"), stage, join(vite, "package.json")], "CAD renderer minification");
await run([process.execPath, publisher, "native-input"], "CAD static-site inputs");

mkdirSync(join(candidate, ".git"), { recursive: true });
writeFileSync(join(candidate, "CNAME"), "cad.semio-tech.com\n");
await run(["repo", join(osDev, "📜️script.ts"), "static-site", "cad", stage, candidate], "CAD private Pages packaging");
await run(["repo", "tools", "exec", "--light", "python", "--", "-I", join(here, "verify-cad-native-site.py"), candidate,
  "--core", join(instance, "modules/📐️cad/semio_hub_cad_component.core.wasm")], "CAD private file verification");
