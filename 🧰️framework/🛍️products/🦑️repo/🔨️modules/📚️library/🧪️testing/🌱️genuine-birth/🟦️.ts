import {prepareRepoCpuTestProfileArgumentsV1} from "../../🏗️build/⏱️profile/📊️cpu/🟨️.mjs";
import { basename, dirname, isAbsolute, join, relative, resolve } from "node:path";
import { realpath } from "node:fs/promises";
import { createHash } from "node:crypto";
import { createRequire } from "node:module";
import { advanceScriptInvocation, createIssuedResourceControlV1, createScriptProcessEnvelope, scriptInvocationEnvironment, withScriptProcessEnvelope, type ScriptInvocation } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { runOwnedCommand } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️owned-execution/🟦️.ts";
import { validateJsonSchemaSubset } from "../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import { createBuildBootstrapCapabilitiesV1 } from "../../🏗️build/📥️caller/📤️child/🟦️.ts";
import { issueRepositoryScriptProvidersV1 } from "../../🏃️process/🔌️providers/🟦️.ts";
import { repoTestArtifactEnvironment } from "../../🏃️process/🌿️environment/🧪️test-output/🟦️.ts";
import { guardArgumentsV1 } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🎛️execution/🟦️.ts";
import policy from "./🔣️.json" with { type: "json" };
import schema from "./🧬️schema/🔣️.json" with { type: "json" };
import {machineStateDirectoryV1} from "../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {refuseBuildV1} from "../../🏗️build/📖️texts/🟦️.ts";
import { refuseTestingV1 } from "../📖️texts/🟦️.ts";

/** 🌱️ Names one declared way of giving a test file a genuine Original process birth. */
export type GenuineBirthV1 = Readonly<{ id: string; arguments: readonly string[]; sdk: boolean; environment: Readonly<Record<string, string>>; after?: string; preparation?: "target-execution"; namespace?: boolean; watcher?: boolean }>;

/** 📋️ Carries the complete authored birth ladder after closed schema admission. */
export type GenuineBirthPolicyV1 = Readonly<{ version: 1; owner: string; maximumElapsedMilliseconds: number; childTimeoutMilliseconds: number; buildMode: "prototype" | "release"; artifactRoute: string; births: readonly GenuineBirthV1[] }>;

/** 📖️ Reads the authored birth ladder and refuses incomplete, duplicate or unreachable declarations. */
export function readGenuineBirthPolicyV1(value: unknown = policy): GenuineBirthPolicyV1 {
  if (validateJsonSchemaSubset(schema, value).length) throw Error("Complete genuine test birth policy required");
  const row = value as GenuineBirthPolicyV1, ids = new Set(row.births.map(birth => birth.id));
  if (ids.size !== row.births.length || row.births[0]!.after !== undefined) throw Error("Unique genuine births starting unconditionally required");
  for (const birth of row.births) if (birth.after !== undefined) new RegExp(birth.after, "u");
  return row;
}

/** 🎯️ Selects the declared birth, or the first unconditional one. */
export function selectGenuineBirthV1(id?: string, declared: GenuineBirthPolicyV1 = readGenuineBirthPolicyV1()): GenuineBirthV1 {
  const birth = id === undefined ? declared.births[0] : declared.births.find(row => row.id === id);
  if (!birth) throw Error("Declared genuine birth required");
  return birth;
}

/** 🪜️ Picks the next declared birth whose trigger matches the previous failure output. */
export function nextGenuineBirthV1(previous: string, failure: string, declared: GenuineBirthPolicyV1 = readGenuineBirthPolicyV1()): GenuineBirthV1 | undefined {
  const start = declared.births.findIndex(row => row.id === previous);
  return declared.births.slice(start + 1).find(row => row.after !== undefined && new RegExp(row.after, "u").test(failure));
}

/** 🔤️ Escapes one test name so bun selects exactly that test. */
export function genuineTestNamePatternV1(name: string): string {
  return "^" + name.replace(/[.*+?^${}()|[\]\\]/gu, "\\$&") + "$";
}

/** 🧾️ Prepares the inventory of all emitted targets once beneath the birth, hands its path and sha256 to `run` and verifies afterwards that every consumed source fact and the producer still hold; a failing `run` skips the verification. */
export async function withTargetExecutionInventoryV1(root: string, environment: NodeJS.ProcessEnv, original: ScriptInvocation, maximumElapsedMilliseconds: number, run: (inventory: Readonly<Record<string, string>>) => Promise<void>): Promise<void> {
  const { targetExecutionPreparationControlV1, prepareTargetExecutionInventoryV1, verifyTargetExecutionInventoryV1 } = await import("../../🏗️build/🏃️execution/🧪️tests/📥️preparation/🟦️.ts");
  const artifacts = environment.SEMIO_TEST_ARTIFACT_DIR;
  if (artifacts === undefined) throw refuseBuildV1("missing", "testing.artifact-directory-required");
  const control = targetExecutionPreparationControlV1(original, { version: 1, maximumElapsedMilliseconds }, () => performance.now()), output = join(artifacts, `execution-inventory-${process.pid}.json`);
  const { digest } = await prepareTargetExecutionInventoryV1(root, output, control);
  await run({ SEMIO_TARGET_EXECUTION_INVENTORY_FILE: output, SEMIO_TARGET_EXECUTION_INVENTORY_SHA256: digest });
  await verifyTargetExecutionInventoryV1(output, digest, control);
}

/** 🏛️ The original checkout of an issued invocation (its `originalRoot` inside a frozen source snapshot, else `root`): where the stores live, whatever snapshot the code runs from. */
function originalRootOf(original: ScriptInvocation, root: string): string {
  const held = (original.capabilities as { originalRoot?: unknown }).originalRoot;
  return typeof held === "string" && isAbsolute(held) ? resolve(held) : root;
}

/** 🏛️ The checkout whose Nx installation a genuine birth uses: the original root, else the checkout whose own `.cache` the machine declares as its state directory (a snapshot lane declares `<live>/.cache`, while the live checkout keeps its installation pointer in `<live>/.nx`, which it does not move below a state directory it does not declare), else `root`. */
export function genuineToolkitRootV1(held: string, environment: Readonly<Record<string, string | undefined>>): string {
  const state = machineStateDirectoryV1(environment);
  return state !== undefined && basename(state) === ".cache" ? dirname(state) : held;
}

/** 🧪️ Describes one test file run inside a genuine Original birth. */
export type GenuineBunTestRequestV1 = Readonly<{ root: string; file: string; birth?: string; pattern?: string; environment?: NodeJS.ProcessEnv; signal?: AbortSignal }>;

/** ▶️ Births the repository process envelope with the real build capabilities and runs one bun test file beneath it; a failing file leaves the whole process birth consumed, so isolate further tests with `pattern`. */
export async function runGenuineBunTestV1(request: GenuineBunTestRequestV1): Promise<void> {
  const declared = readGenuineBirthPolicyV1(), birth = selectGenuineBirthV1(request.birth, declared), root = resolve(request.root);
  const source = isAbsolute(request.file) ? request.file : resolve(root, request.file), local = relative(root, source).replaceAll("\\", "/");
  if (local === "" || local.startsWith("..") || isAbsolute(local)) throw Error("Test file beneath the workspace root required");
  const environment: NodeJS.ProcessEnv = { ...process.env, ...request.environment, SEMIO_WORKSPACE_ROOT: root, ...birth.environment };
  environment.SEMIO_BUILD_MODE ??= declared.buildMode;
  Object.assign(environment, repoTestArtifactEnvironment(root, declared.artifactRoute, environment));
  issueRepositoryScriptProvidersV1(environment);
  const capabilities = await createBuildBootstrapCapabilitiesV1(root, birth.arguments, environment);
  const envelope = createScriptProcessEnvelope({ version: 1, owner: declared.owner, maximumElapsedMilliseconds: declared.maximumElapsedMilliseconds }, capabilities, Date.now());
  const label = "build:genuine-test";
  const launch = async (original: ScriptInvocation, extra: Readonly<Record<string, string | undefined>> = {}): Promise<void> => {
    await advanceScriptInvocation(original, label, "running");
    const remaining = original.control.remainingMilliseconds();
    if (remaining === null || remaining < 1) throw Error("Finite genuine test budget required");
    await runOwnedCommand(process.execPath, [...guardArgumentsV1(process.execPath, ["test",...prepareRepoCpuTestProfileArgumentsV1(environment), "--timeout", String(declared.childTimeoutMilliseconds), "./" + local, ...(request.pattern === undefined ? [] : ["--test-name-pattern", request.pattern])], environment)], root, label, Math.floor(remaining), {
      env: scriptInvocationEnvironment(original, { ...environment, ...extra, SEMIO_GENUINE_BIRTH: birth.id }),
      signal: request.signal ? AbortSignal.any([original.control.signal, request.signal]) : original.control.signal,
      onProgress: () => advanceScriptInvocation(original, label, "running"),
    });
  };
  const start = (original: ScriptInvocation, extra: Readonly<Record<string, string | undefined>> = {}): Promise<void> => birth.preparation === undefined ? launch(original, extra) : withTargetExecutionInventoryV1(root, environment, original, declared.childTimeoutMilliseconds, inventory => launch(original, { ...extra, ...inventory }));
  await withScriptProcessEnvelope(envelope, async original => {
    if (!birth.sdk) return start(original);
    const withSdk = async (namespace: Readonly<Record<string, string | undefined>> = {}): Promise<void> => {
    const { nxInstallationPathV1 } = await import("../../⚡️caching/🚀️bootstrap/🛠️tools/🔗️activation/🟦️.ts"), { withRepositoryToolingStoreV1 } = await import("../../⚡️caching/💾️storage/🔒️enforcement/🛠️tools/🟦️.ts"), { withNxToolingUseV1, nxToolingUseStorageV1 } = await import("../../⚡️caching/🚀️bootstrap/🛠️tools/📥️use/🟦️.ts");
    return withRepositoryToolingStoreV1(originalRootOf(original, root), original, createIssuedResourceControlV1(original, "fixture:tooling-store", 0), async (_store, phase) => {
      const { newestNxAuthorizerBundleV1 } = await import("../../⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/📦️bundle/🟦️.ts");
      const toolkitRoot = await realpath(nxInstallationPathV1(genuineToolkitRootV1(originalRootOf(original, root), environment))), identity = basename(toolkitRoot), bundle = newestNxAuthorizerBundleV1(dirname(dirname(toolkitRoot)), identity);
      if (bundle === undefined) throw refuseTestingV1("invalid","genuine-birth.installed-nx-authorizer-bundle-required");
      return withNxToolingUseV1(nxToolingUseStorageV1(originalRootOf(original, root)), { identity, toolkitRoot, authorizer: basename(bundle), invocation: original }, phase, () => start(original, { SEMIO_NX_TOOLING_ROOT: toolkitRoot, SEMIO_NX_TOOLING_IDENTITY: identity, SEMIO_NX_AUTHORIZER_ROOT: bundle, ...namespace }));
    });
    };
    if (!birth.namespace) return withSdk();
    const { nxInstallationPathV1 } = await import("../../⚡️caching/🚀️bootstrap/🛠️tools/🔗️activation/🟦️.ts"), { withRepositoryNxStorageV1 } = await import("../../⚡️caching/💾️storage/🔒️enforcement/🔌️nx/🟦️.ts"), { prepareNxGraphCacheStorageV1 } = await import("../../⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️graph/🟦️.ts"), { prepareNxToolingStorageV1 } = await import("../../⚡️caching/🚀️bootstrap/🛠️tools/🟦️.ts"), { projectionAdmissionV1 } = await import("../../🏗️build/📥️source/🔏️closure/🔁️dependencies/🟦️.ts");
    const phase = createIssuedResourceControlV1(original, "fixture:nx-storage", 0);
    await prepareNxToolingStorageV1(originalRootOf(original, root), original, phase);
    await prepareNxGraphCacheStorageV1(originalRootOf(original, root), original, phase, 0, "queued");
    return withRepositoryNxStorageV1(originalRootOf(original, root), original, phase, async bind => {
      const identity = basename(await realpath(nxInstallationPathV1(genuineToolkitRootV1(originalRootOf(original, root), environment)))), admission = projectionAdmissionV1(createRequire(import.meta.url)("../../🟨️.mjs"));
      admission.admit();
      const watcher = birth.watcher ? createHash("sha256").update(`${root}\0${birth.id}`).digest("hex").slice(0, 24) : undefined, bound = await bind(identity, watcher === undefined ? null : createHash("sha256").update(`${root}\0${birth.id}\0graph`).digest("hex"), admission.identity(), root, watcher);
      try { return await withSdk({ ...bound.environment, SEMIO_NX_IMPLEMENTATION_IDENTITY: admission.identity(), SEMIO_NX_WATCHER_IDENTITY: watcher }); } finally { await bound.release(); }
    });
  });
}
