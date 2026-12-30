/** 🧪️ Oracle of the shared cargo profile selector crate: runs the TypeScript profile policy and cargo configuration argument builders on generated inputs and writes the language-agnostic vectors the Rust crate reads.
 * From the repository root: `node --experimental-transform-types --import <folder>/json-hook.mjs <this file> [--check]`, or `repo tools exec bun -- run <this file> [--check]`; `--check` compares instead of writing, `RECORD_OUT` names another file. */
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";

const ROOT = resolve(process.cwd());
const PROFILE = `${ROOT}/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile`;
const check = process.argv.includes("--check");
const run = <T>(body: () => T) => { try { return { ok: body() ?? null } as const; } catch (error) { return { error: error instanceof Error ? error.message : String(error) } as const; } };

const policy = await import(`${PROFILE}/🟦️.ts`);
const cargo = await import(`${ROOT}/🧰️framework/🔨️modules/🏃️process/🏗️build/🎚️mode/⚙️cargo/🟦️.ts`);
const native = await import(`${ROOT}/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🟦️.ts`);
const constraints = JSON.parse(readFileSync(`${PROFILE}/📋️constraints/🔣️.json`, "utf8")) as { owners: Record<string, string> };
const schema = JSON.parse(readFileSync(`${PROFILE}/🧬️schema/🔣️.json`, "utf8")).definitions.PolicyProtocol.const;

const owners: [string, "repository" | "isolated"][] = [
  ["🌎️hub/Cargo.toml", "repository"], ["Cargo.toml", "repository"], ["🧰️framework/Cargo.toml", "repository"],
  ["✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📊️csv/Cargo.toml", "repository"], ["🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/📦️packages/🦀️rust/Cargo.toml", "repository"],
  ["🌎️hub/Cargo.toml", "isolated"], ["Unregistered/Cargo.toml", "repository"], ["Unregistered/Cargo.toml", "isolated"],
];
for (const [owner] of owners) if (owner !== "Unregistered/Cargo.toml" && !(owner in constraints.owners)) throw Error(`unknown owner ${owner}`);
const lean: string[] = schema.componentLinks.prototype.lean, leanName = lean[0]!, localName: string = schema.componentLinks.prototype.local[0], bound: number = schema.maximumSelectors;
const lowCompositions = [undefined, ["semio-hub-dag-component"], [leanName], [leanName, "semio-hub-dag-component"], ["semio-hub-dag-component", leanName], [leanName, lean[1]!], [], [localName], [localName, "semio-hub-dag-component"]];
const base = { version: 1 } as const;
const requests: Record<string, unknown>[] = [];
for (const mode of ["prototype", "release"]) {
  for (const target of ["aarch64-apple-darwin", "x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"]) for (const operation of ["build", "test", "check"]) requests.push({ ...base, mode, target, producer: "artifact", operation });
  for (const compositions of lowCompositions) requests.push({ ...base, mode, target: "wasm32-wasip2", producer: "artifact", operation: "build", ...(compositions === undefined ? {} : { compositions }) });
  requests.push({ ...base, mode, target: "wasm32-wasip2", producer: "wasm-component", operation: "build" });
  requests.push({ ...base, mode, target: "wasm32-wasip2", producer: "wasm-component", operation: "build", compositions: [leanName] });
  requests.push({ ...base, mode, target: "aarch64-apple-darwin", producer: "descriptor-emitter", operation: "build" });
  requests.push({ ...base, mode, target: "x86_64-unknown-linux-gnu", producer: "descriptor-emitter", operation: "build" });
  for (const producer of ["browser-canvas", "browser-module"]) {
    requests.push({ ...base, mode, target: "wasm32-unknown-unknown", producer, operation: "build" });
    for (const selectedManifest of [...schema.browserLeanManifests, ...schema.browserLeanCanvasManifests, "x/Cargo.toml"]) requests.push({ ...base, mode, target: "wasm32-unknown-unknown", producer, operation: "build", selectedManifest });
    requests.push({ ...base, mode, target: "wasm32-unknown-unknown", producer, operation: "test", selectedManifest: schema.browserLeanManifests[0] });
  }
  requests.push({ ...base, mode, target: "wasm32-unknown-unknown", producer: "artifact", operation: "build" });
}
const invalid = [
  { ...base, mode: "debug", target: "aarch64-apple-darwin", producer: "artifact", operation: "build" }, { ...base, mode: "release", target: "riscv", producer: "artifact", operation: "build" },
  { ...base, mode: "release", target: "aarch64-apple-darwin", producer: "wasm-component", operation: "build" }, { ...base, mode: "release", target: "wasm32-wasip2", producer: "descriptor-emitter", operation: "build" },
  { ...base, mode: "release", target: "wasm32-wasip2", producer: "browser-module", operation: "build" }, { version: 2, mode: "release", target: "aarch64-apple-darwin", producer: "artifact", operation: "build" },
  { ...base, mode: "release", target: "aarch64-apple-darwin", producer: "artifact", operation: "install" }, { ...base, mode: "release", target: "aarch64-apple-darwin", producer: "artifact", operation: "build", extra: 1 },
  { ...base, mode: "release", target: "wasm32-wasip2", producer: "artifact", operation: "build", compositions: ["a", "a"] }, { ...base, mode: "release", target: "wasm32-wasip2", producer: "artifact", operation: "build", compositions: ["-a"] },
  { ...base, mode: "release", target: "wasm32-wasip2", producer: "artifact", operation: "build", compositions: ["a b"] }, { ...base, mode: "release", target: "aarch64-apple-darwin", producer: "artifact", operation: "build", selectedManifest: "" },
  { ...base, mode: "release", producer: "artifact", operation: "build" }, "text", null,
];
const small = owners.filter(([owner, kind]) => kind === "isolated" || owner.includes("csv") || owner.startsWith("Unregistered"));
const large = owners.filter((row) => !small.includes(row));
const keyed = (request: unknown) => { const row = (request ?? {}) as { mode?: string; producer?: string; target?: string; operation?: string; compositions?: string[]; selectedManifest?: string }; return row.operation === "build" && row.selectedManifest === undefined && (row.compositions === undefined || row.compositions.length === 1) && ["aarch64-apple-darwin", "wasm32-wasip2", "wasm32-unknown-unknown"].includes(row.target ?? ""); };
const rendered = [...requests, ...invalid].flatMap((request) => [...small, ...(keyed(request) ? large : [])].map(([owner, kind]) => ({ request, owner, kind })));
const trimmed = rendered;
const renders = trimmed.map(({ request, owner, kind }) => ({ request, owner, kind, result: run(() => { const value = policy.renderCargoProfileConfigurationV1(request, owner, kind); const plan = value.plan; return { selectors: [...value.selectors], profile: plan.profile, role: plan.role, target: plan.target, host: plan.host, packageOverrides: plan.packageOverrides.map((row: { package: string; optLevel: string }) => [row.package, row.optLevel]) }; }) }));

const leans = ["prototype", "release"].flatMap((mode) => [...lean.slice(0, 3), "semio-hub-dag-component", "unknown"].map((name) => ({ mode, name, result: run(() => policy.usesLeanCargoComponentProfileV1(mode, name)) })));
const ltos = ["prototype", "release"].flatMap((mode) => ["aarch64-apple-darwin", "wasm32-wasip2", "wasm32-unknown-unknown"].flatMap((target) => [[leanName], ["semio-hub-dag-component"], [leanName, "semio-hub-dag-component"], [localName], [localName, "semio-hub-dag-component"]].map((compositions) => ({ mode, target, compositions, result: run(() => policy.cargoArtifactProfileLtoV1({ mode, target, compositions })) }))));
const compositionsOf = [["build", "-p", "b", "--package", "a", "-pc"], ["build", "--package=z", "-p", "a", "--", "-p", "zz"], ["build", "--workspace"], ["build", "--exclude", "a", "-p", "b"], ["build", "-p"], ["build", "-p", "-x"], ["build"], ["build", "--all", "-p", "a"], ["build", "-p", "a", "-p", "a"], ["build", "-p", "a_b-c"]].map((args) => ({ args, result: run(() => policy.selectedCargoProfileCompositionsV1(args) ?? null) }));

const selectorSets = [
  ["profile.prototype.opt-level=0"], [], ["profile.release.lto=\"thin\"", "profile.release.debug=0"], ["profile.prototype.a=1", "profile.release.a=1"], ["x.prototype.a=1"], ["profile.prototype.a=1", "profile.prototype.a=1"], [""],
  ["profile.prototype.a=\"é\u{1f600}\""], ["profile.prototype." + "x".repeat(4090)], ["profile.prototype." + "x".repeat(4078)], ["profile.prototype.a=1\0"],
  Array.from({ length: bound }, (_, index) => `profile.prototype.k${index}=1`), Array.from({ length: bound + 1 }, (_, index) => `profile.prototype.k${index}=1`),
].map((value) => value as string[]);
const argSets = [[], ["build", "--locked", "--", "-Zfoo"], ["build", "--profile", "prototype"], ["--", "a"], ["build", "--config", "x=1", "--", "--config", "y=2"], Array.from({ length: 512 }, (_, index) => `a${index}`), Array.from({ length: 513 }, (_, index) => `a${index}`), ["x".repeat(4096)], ["x".repeat(4097)], ["build\0"]];
const appends = ["prototype", "release", "dev", ""].flatMap((mode) => argSets.flatMap((args, i) => selectorSets.slice(0, i % 3 === 0 ? 13 : 5).map((selectors) => ({ mode, args, selectors, result: run(() => [...cargo.appendCargoProfileConfigurationArgumentsV1(args, mode, selectors)]) }))));
const appendsCompact = appends.filter((row, index) => JSON.stringify(row).length < 40000 && index % 2 === 0);

const config = ["/b/build", "/b/with space/é", "relative/b", "/b\0x", ""].flatMap((buildDirectory) => [undefined, "/c/config.toml", "rel.toml"].flatMap((configuration) => [
  ["build", "--profile", "release"], ["build", "--", "-Zx"], [], ["build", "--config", "build.build-dir=\"/b/build\"", "--", "x"], ["build", "--config=build.build-dir=\"/b/build\""], ["build", "--config", "build.build-dir=\"/other\""],
  ["build", "--config", "/c/config.toml", "--config", "k=1"], ["build", "--config=/c/config.toml"], ["build", "--config"], ["build", "--config="], ["build", "--config", "k=1", "--", "--config", "build.build-dir=\"/zz\""],
].map((args) => ({ args, configuration: configuration ?? null, buildDirectory, result: run(() => native.cargoConfigurationArgumentsV1(args, configuration, buildDirectory)) }))));

const lease = await import(`${ROOT}/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🔒️lease/🟦️.ts`);
const profileArgs = [[], ["build"], ["build", "--release"], ["build", "--profile", "release"], ["build", "--profile=prototype"], ["build", "--profile"], ["build", "--release", "--profile", "release"], ["build", "--", "--release"], ["build", "--profile", "prototype", "--", "x"], ["build", "--profile", ""], ["build", "--profile=", "x"]];
const requestedProfiles = profileArgs.map((args) => ({ args, result: run(() => lease.cargoRequestedProfileV1(args) ?? null) }));
const artifactArguments = ["prototype", "release", "dev"].flatMap((mode) => profileArgs.flatMap((args) => [undefined, "/c/config.toml"].map((compilerConfiguration) => ({ mode, args, configuration: compilerConfiguration ?? null, buildDirectory: "/b/build", result: run(() => native.cargoArtifactArgumentsV1(args, { mode, compilerConfiguration, buildDirectory: "/b/build" })) }))));

const outputs: Record<string, { path: string; value: unknown }> = {
  vectors: { path: process.env.RECORD_OUT ?? `${PROFILE}/🧪️tests/🦀️rust/🧫️fixtures/🔣️.json`, value: {
    recordedFrom: "TypeScript cargo profile policy (🦀️profile/🟦️.ts), cargo selector arguments (⚙️cargo/🟦️.ts) and native-build cargoConfigurationArgumentsV1 via record-profile-vectors.ts",
    renders, leans, ltos, compositionsOf, appends: appendsCompact, config, requestedProfiles, artifactArguments,
  } },
};
let failed = 0;
for (const [name, { path, value }] of Object.entries(outputs)) {
  const text = JSON.stringify(value, null, 1) + "\n";
  if (check) { const stored = existsSync(path) ? readFileSync(path, "utf8") : ""; if (stored !== text) { failed++; console.error(`DIFFERS ${name}: ${path}`); } else console.log(`same ${name}`); }
  else { mkdirSync(dirname(path), { recursive: true }); writeFileSync(path, text); console.log(`wrote ${name}: ${text.length} bytes, ${renders.length} renders, ${appendsCompact.length} appends, ${config.length} config`); }
}
process.exit(failed ? 1 : 0);
