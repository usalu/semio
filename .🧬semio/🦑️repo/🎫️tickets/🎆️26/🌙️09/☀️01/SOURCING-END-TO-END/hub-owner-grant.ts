import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const root = process.cwd();
const base = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build";
const load = (path: string) => import(pathToFileURL(resolve(root, base, path)).href);
const { parseBuildInvocationV1 } = await load("🧭️invocation/🟦️.ts");
const { createNativeBuildCallerCapabilitiesV1, readBuildAuthoringCapabilitiesV1, issueBuildTaskEnvironmentV1 } = await load("📥️caller/🟦️.ts");
const { createBuildBootstrapCapabilitiesV1 } = await load("📥️caller/📤️child/🟦️.ts");
const raw = process.argv.slice(2);
const selfTest = raw[0] === "--self-test";
if (selfTest) raw.shift();
if (raw[0] === "--") raw.shift();
const child = { maximumElapsedMilliseconds: 86400000, idleMilliseconds: 3600000 };
if (raw[0] === "./📜️script.ts") {
  const { rootDevHubFreshCapabilitiesV1 } = await load("../🎛️commands/🛠️dev/🌱️birth/🟦️.ts");
  const argv = raw.slice(1);
  const environment = { ...process.env, SEMIO_BUILD_MODE: "release", SEMIO_SCRIPT_CAPABILITIES: undefined };
  const defaults = await rootDevHubFreshCapabilitiesV1(root, argv, environment);
  if (!defaults) throw Error("Expected the direct Hub release request");
  const grant = { ...defaults, native: { ...defaults.native, child } };
  const admitted = await rootDevHubFreshCapabilitiesV1(root, argv, { ...environment, SEMIO_SCRIPT_CAPABILITIES: JSON.stringify(grant) });
  if (JSON.stringify(admitted?.native) !== JSON.stringify(grant.native)) throw Error("The direct Hub route changed the native grant");
  console.log(selfTest ? "Direct Hub bootstrap accepts the bounded native grant" : JSON.stringify(grant));
  process.exit(0);
}
const selected = parseBuildInvocationV1(raw, process.env);
if (selected.tool !== "nx" || selected.args[0] !== "run" || selected.args[1] !== "os-hub:local-hub-owner:release" || !selected.args.includes("--offload=never")) throw Error("Expected the local-only Hub release request");
const defaults = createNativeBuildCallerCapabilitiesV1(root, selected.args, selected.tool, { ...process.env, SEMIO_BUILD_MODE: "release" });
const grant = { ...defaults, native: { ...defaults.native, child } };
readBuildAuthoringCapabilitiesV1(root, selected.args, selected.tool, grant);
const expanded = await createBuildBootstrapCapabilitiesV1(root, raw, { ...process.env, SEMIO_BUILD_MODE: "release", SEMIO_SCRIPT_CAPABILITIES: JSON.stringify(grant) });
if (JSON.stringify(expanded.native) !== JSON.stringify(grant.native)) throw Error("Bootstrap changed the native grant");
if (selfTest) {
  let rejected = false;
  try { readBuildAuthoringCapabilitiesV1(root, [...selected.args, "unauthorized"], selected.tool, grant); } catch { rejected = true; }
  if (!rejected) throw Error("Changed request was accepted");
  rejected = false;
  try { readBuildAuthoringCapabilitiesV1(root, selected.args, selected.tool, { ...grant, native: { ...grant.native, child: { ...grant.native.child, maximumElapsedMilliseconds: 86400001 } } }); } catch { rejected = true; }
  if (!rejected) throw Error("Excessive deadline was accepted");
  const routing = await import(pathToFileURL(resolve(root, "🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts")).href);
  const envelope = routing.createScriptProcessEnvelope({ version: 1, owner: "hub-grant-projection-test", maximumElapsedMilliseconds: 60000 }, expanded, Date.now());
  await routing.withScriptProcessEnvelope(envelope, async (invocation: any) => {
    const execution = { kind: "command", nativeOwnerCommand: { kind: "native-owner-command", manifest: "🌎️hub/📦️packages/🦀️rust/Cargo.toml", workingDirectory: "🌎️hub/📦️packages/🦀️rust", program: "repo", arguments: [resolve(root, "🌎️hub/📦️packages/🦀️rust/📜️script.ts"), "local-hub-owner"] } };
    const environment = issueBuildTaskEnvironmentV1(root, invocation, execution, ["http://127.0.0.1:8789", "--packages", "stdio,stdio-text,gis,sourcing,space"], process.env);
    const child = JSON.parse(environment.SEMIO_SCRIPT_PROCESS_INVOCATION!);
    if (JSON.stringify(child.capabilities.child) !== JSON.stringify(grant.native.child) || child.capabilities.command.arguments[1] !== "local-hub-owner") throw Error("Hub owner projection changed the grant");
  });
  console.log("Hub grant bootstrap, owner projection, and negative checks passed");
} else console.log(JSON.stringify(grant));
