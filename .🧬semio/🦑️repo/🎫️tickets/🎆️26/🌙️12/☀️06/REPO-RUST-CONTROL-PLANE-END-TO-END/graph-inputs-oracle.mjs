import { writeFileSync } from "node:fs";
const B = "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build";
const coordinates = await import(B + "/🕸️graph/📥️inference/📍️coordinates/🟨️.mjs");
const policyMod = await import(B + "/🕸️graph/📥️inference/🎯️target-policy/🟨️.mjs");
policyMod.wire({ coordinates });
const { targetBuildModes } = await import(B + "/🎚️mode/🟨️.mjs");
const assembly = await import(B + "/🕸️graph/📥️inference/🧱️project-assembly/🟨️.mjs");
const { POLICY } = coordinates;
const names = ["build", "test", "check", "dev", "serve", "setup", "install", "format", "generate", "test-e2e", "build-release", "build-prototype", "publish", "hub-live-catalog-check", "🏭️generator", "unknown-thing", "wasm", "canonical-architecture", "cpp-test", "serve-e2e", "doctor", "verify", "deps-cargo", "os"];
const shapes = {
  bare: {},
  command: { command: "repo ./📜️script.ts x" },
  options: { options: { command: "repo ./📜️script.ts verify", cwd: "{projectRoot}/sub", env: { A: "1" } } },
  verify: { options: { command: "repo x verify" } },
  uncachedFlag: { cache: false },
  cachedFlag: { cache: true },
  inputs: { inputs: ["a", { env: "X" }] },
  outputs: { outputs: ["{projectRoot}/dist"] },
  noop: { executor: "repo:noop" },
  declared: { metadata: { semio: { cache: { version: 1, class: "deterministic", reason: "pure-function-of-inputs" } } } },
  refused: { metadata: { semio: { cache: { version: 1, class: "deterministic", reason: "nope" } } } },
  conflict: { command: "repo x", options: { command: "repo y" } },
  configurations: { options: { command: "repo x", env: { B: "2" } }, configurations: { ci: { env: { C: "3" } } }, defaultConfiguration: "release" },
  fixed: { metadata: { semio: { buildMode: { fixed: "release" } } } },
};
function pipeline(name, target, root, ownsScript) {
  const base = { ...(POLICY.targetDefaults?.[name] ?? {}), ...target, ...(target.cache === false && target.inputs === undefined ? { inputs: ["default"] } : {}) };
  const inherited = policyMod.targetWithDefaults(base, root, ownsScript);
  if (typeof inherited.options?.cwd === "string") inherited.options = { ...inherited.options, cwd: inherited.options.cwd.replaceAll("{projectRoot}", root).replaceAll("{workspaceRoot}", "/w") };
  const policy = policyMod.targetPolicy(name, inherited, undefined, "p:" + name);
  if (POLICY.serialTargets?.includes(name)) policy.parallelism = false;
  return targetBuildModes(name, policyMod.cachedOutputsAdmittedV1(policy));
}
const excluding = (name) => ["build", "generate"].some((head) => name === head || name.startsWith(head + "-")) || policyMod.targetExclusionsV1(name) !== undefined;
const policy = [];
for (const name of names) for (const [shape, target] of Object.entries(shapes)) for (const [root, ownsScript] of [[".", false], ["libs/p", true]]) {
  if (root !== "." && excluding(name)) continue;
  const id = [name, shape, root, ownsScript].join("|");
  try { policy.push({ id, name, root, ownsScript, target: structuredClone(target), expected: pipeline(name, structuredClone(target), root, ownsScript) }); }
  catch (error) { policy.push({ id, name, root, ownsScript, target: structuredClone(target), error: true }); }
}
const native = [];
for (const runsTests of [false, true]) for (const [id, generated, declared] of [
  ["empty", [], []],
  ["replaced", [], ["default", "^default", "production", "^production", "nativeSources", "^nativeTestSources"]],
  ["extras", ["commandSources0", { env: "L" }], ["default", { env: "SEMIO_TEST_LEVEL" }, "x", { env: "SEMIO_TEST_LEVEL" }, "x"]],
]) native.push({ id: id + "|" + runsTests, runsTests, generated, declared, expected: assembly.nativeTargetInputsV1(runsTests, generated, declared) });
writeFileSync(process.argv[2], JSON.stringify({ policy, native }, null, 1) + "\n");
console.log(policy.length, native.length);
