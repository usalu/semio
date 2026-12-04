import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { basename, dirname, isAbsolute, join, resolve } from "node:path";
import { CargoProvenanceSessionV1, buildCargoArtifacts, recheckCargoLiveOriginV1, withCapturedCargoArtifactsTaskV1 } from "../../🟦️.ts";
import { publishedCargoArtifactDirectoryV1 } from "../../📤️published/🟦️.ts";
import { captureCheckoutSnapshotV1 } from "../../../../🏗️build/📸️checkout-snapshot/🟦️.ts";
import { createScriptProcessEnvelope, withScriptProcessEnvelope } from "../../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import { lawBuildOptionsV1, lawCompilerConfigurationV1, withIssuedLawStorageV1 } from "../🦀️cargo/🟦️.ts";
import { loadProductFunctionsV1 } from "../../../../🧪️testing/🧩️extracted-function/🟦️.ts";
import { completedCargoClosureRosterV1 } from "../../🧾️receipt/📦️retention/📋️inventory/🟦️.ts";
import fixture from "./🔣️.json" with { type: "json" };
import locks from "./🔒️locks.json" with { type: "json" };

test("an observed build-script read keeps an ancestor lock in the source roster", () => {
  const root = resolve("lock-scope-law"), manifest = join(root, "hub", "Cargo.toml"), parentLock = join(root, "Cargo.lock"), selectedLock = join(root, "hub", "Cargo.lock"), build = join(root, "build"), target = join(root, "target"), sha = "a".repeat(64);
  const origin = { version: 1 as const, workspace: root, mode: "prototype" as const, manifest, cwd: root, buildDirectory: build, targetDirectory: target, cargoHome: join(root, "cargo") };
  const observation = { version: 1 as const, manifest, cwd: root, command: "cargo", args: [], buildDirectory: build, builtAtMs: 1, status: 0, cancelled: false, observedAtMs: 2, units: [{ message: { package_id: "law", target: { kind: ["custom-build"] } }, observedAtMs: 2, depInfo: [], inputs: [], artifacts: [] }], buildScripts: [], compilerResources: [], compilerResourceRoot: null, invocationInputs: [{ path: selectedLock, sha256: sha }], buildResources: [{ package_id: "law", out_dir: join(build, "out"), path: join(build, "reads.jsonl"), sha256: sha, observedAtMs: 2, resources: [{ input: { kind: "read" as const, path: parentLock }, sha256: sha }] }] };
  expect(completedCargoClosureRosterV1(observation, origin).find(row => row.path === parentLock)).toMatchObject({ kind: "file", sha256: sha, custody: "current" });
});

test("Cargo workspace authority rejects forged plans and membership drift", async () => {
  const root = resolve("lock-scope-law"), manifest = join(root, "hub", "member", "Cargo.toml"), control = {}, environment = { CARGO_HOME: root }; let actual = "";
  const captureOwnedCommandV1 = async (command: string, args: string[], cwd: string, options: { control: unknown; env: unknown }) => {
    expect(command).toBe("cargo"); expect(cwd).toBe(root); expect(options).toEqual({ control, env: environment });
    expect(args).toEqual(["locate-project", "--workspace", "--message-format", "plain", "--manifest-path", manifest, "--config", "x=y", "-Zunstable-options"]);
    return join(root, actual, "Cargo.toml") + "\n";
  };
  const verify = (await loadProductFunctionsV1(new URL("../../🟦️.ts", import.meta.url), ["requireActualCargoWorkspaceV1"], { basename, dirname, isAbsolute, resolve, captureOwnedCommandV1 })).requireActualCargoWorkspaceV1;
  for (const row of locks.authority) {
    actual = row.actual;
    const result = verify(manifest, ["--config", "x=y", "-Zunstable-options", "--", "--config", "ignored"], root, environment, control, resolve(root, row.planned));
    if (row.outcome === "accept") expect(await result, row.id).toBe(resolve(root, row.actual));
    else await expect(result, row.id).rejects.toThrow("Cargo planning workspace differs from actual selected workspace");
  }
});

test("Cargo recipe observes only the selected workspace lock", async () => {
  const root = resolve("lock-scope-law"), observed: string[][] = [];
  const ports = { dirname, join, resolve, homedir: () => root, existsSync: () => false, readFileSync: () => "", checkoutSnapshotProtocolV1: () => ({ receiptName: "snapshot" }),
    CurrentPhysicalOwnerV1: class {}, cargoProvenancePhysicalControlV1: () => ({}), cargoProvenanceProgressSinkV1: () => () => {}, cargoProvenanceConsoleSinkV1: () => () => {}, checkResourceLeaseControl: () => {}, cargoLockRootsV1: () => [], cargoTargetRecipeEnvironmentV1: () => ({}),
    cargoRecipeInputsV1: async (paths: string[]) => { observed.push(paths); return { inputs: [], recheck: async () => {} }; }, recheckCargoResolverLockV1: async () => {} };
  const recipe = (await loadProductFunctionsV1(new URL("../../🟦️.ts", import.meta.url), ["cargoArtifactTargetRecipeV1"], ports)).cargoArtifactTargetRecipeV1;
  for (const row of locks.selections) {
    await recipe(join(root, row.manifest), [], { cwd: root, buildDirectory: root, mode: "prototype" }, { control: {}, environment: { CARGO_HOME: root }, commandPort: { command: "cargo", args: [], compilerIdentity: "cargo", toolchainIdentity: "rustc" } }, resolve(root, row.workspace), row.pinned ? {} : undefined);
    const paths = observed.pop()!.filter(path => path.endsWith("Cargo.lock"));
    expect(paths, row.id).toEqual(row.pinned ? [] : [join(root, row.workspace, "Cargo.lock")]);
  }
});

test("live Cargo origin authority cannot be forged", async () => {
  await expect(recheckCargoLiveOriginV1({} as never, {} as never, "0".repeat(64))).rejects.toThrow("Actual compiler source-origin proof and receipt required");
  expect(() => new CargoProvenanceSessionV1({ invocation: () => { throw Error("unused"); }, recheck: async () => {} }, undefined, undefined, undefined, {} as never)).toThrow("Actual Cargo live source authority required");
  expect(() => new CargoProvenanceSessionV1({ invocation: () => { throw Error("unused"); }, recheck: async () => {} }, undefined, undefined, undefined, undefined, { root: "/forged" })).toThrow("Actual Cargo workspace selection required");
});

test("actual Cargo snapshot receipt proves live source and rejects publication drift", async () => {
  const envelope = createScriptProcessEnvelope({ version: 1, owner: "live-origin-law", maximumElapsedMilliseconds: 0 }, {}, Date.now());
  let driftInjected = false, originalPreserved = false, driftReason = "";
  await expect(withScriptProcessEnvelope(envelope, invocation => withIssuedLawStorageV1(invocation, new AbortController().signal, async (held, control) => {
    const live = join(held.root, "w"), workspace = join(live, locks.workspace), source = join(workspace, "src", "main.rs");
    mkdirSync(join(workspace, "src"), { recursive: true });
    writeFileSync(join(live, "Cargo.lock"), "version = 3\n");
    writeFileSync(join(workspace, "Cargo.toml"), fixture.manifest);
    writeFileSync(join(workspace, "Cargo.lock"), fixture.lock);
    writeFileSync(source, fixture.source);
    const snapshot = await captureCheckoutSnapshotV1({ workspace: live, state: join(held.root, "s"), entries: ["Cargo.lock", locks.workspace], environment: { ...process.env, SEMIO_LANGUAGE: "en" } });
    const manifest = join(snapshot.root, locks.workspace, "Cargo.toml"), policy = { version: 1 as const, mode: "prototype" as const, cwd: snapshot.root, buildDirectory: join(held.root, "b"), leaseDirectory: join(held.root, "l"), captureDirectory: join(held.root, "c"), compilerConfiguration: lawCompilerConfigurationV1(held.root), budgetMs: 120000 };
    const metadata = spawnSync("cargo", ["metadata", "--locked", "--offline", "--no-deps", "--format-version", "1", "--manifest-path", manifest], { cwd: snapshot.root, encoding: "utf8" });
    expect(metadata.status, metadata.stderr).toBe(0);
    expect(JSON.parse(metadata.stdout).workspace_root).toBe(join(snapshot.root, locks.workspace));
    let published = "", digest = "";
    const consume = (capture: Parameters<typeof withCapturedCargoArtifactsTaskV1>[0]) => withCapturedCargoArtifactsTaskV1(capture, async view => {
      expect(view.liveOrigin).toBeDefined();
      expect(createHash("sha256").update(view.observation).digest("hex")).toBe(view.observationSha256);
      await recheckCargoLiveOriginV1(view.liveOrigin!, control, view.observationSha256);
      await expect(recheckCargoLiveOriginV1(view.liveOrigin!, control, "0".repeat(64))).rejects.toThrow();
      const inputs = JSON.parse(view.observation).invocationInputs as { path: string }[];
      expect(inputs.some(row => row.path === join(snapshot.root, "Cargo.lock"))).toBe(false);
      expect(inputs.some(row => row.path === join(snapshot.root, locks.workspace, "Cargo.lock"))).toBe(true);
      for (const row of locks.cases) {
        const path = join(live, row.path), original = readFileSync(path);
        try {
          if (row.mutation === "remove") rmSync(path); else writeFileSync(path, Buffer.concat([original, Buffer.from("\n# drift\n")]));
          if (row.outcome === "accept") await recheckCargoLiveOriginV1(view.liveOrigin!, control, view.observationSha256);
          else await expect(recheckCargoLiveOriginV1(view.liveOrigin!, control, view.observationSha256), row.id).rejects.toThrow();
        } finally { writeFileSync(path, original); }
      }
      const [name, captured] = [...view.files.entries()][0]!;
      published = join(publishedCargoArtifactDirectoryV1(held.storage.backing.root, manifest, "prototype"), name);
      digest = createHash("sha256").update(readFileSync(captured)).digest("hex");
    });
    const options = () => lawBuildOptionsV1(held, control, { liveSourceOrigin: { workspace: live, control }, consume, ...(process.env.SEMIO_TEST_RUSTC ? { environment: { RUSTC: process.env.SEMIO_TEST_RUSTC, CARGO_BUILD_RUSTC_WRAPPER: "", RUSTC_WRAPPER: "", RUSTC_WORKSPACE_WRAPPER: "" } } : {}) });
    await buildCargoArtifacts(manifest, [], policy, options());
    expect(digest).toMatch(/^[a-f0-9]{64}$/u);
    expect(createHash("sha256").update(readFileSync(published)).digest("hex")).toBe(digest);
    try { await buildCargoArtifacts(manifest, [], policy, { ...options(), validate: () => { driftInjected = true; writeFileSync(source, fixture.changed); } }); }
    catch (error) { driftReason = String(error); throw error; }
    finally { writeFileSync(source, fixture.source); originalPreserved = createHash("sha256").update(readFileSync(published)).digest("hex") === digest; }
  }))).rejects.toThrow();
  expect(driftInjected).toBe(true);
  expect(driftReason).toContain("Live compiler source changed during validation");
  expect(originalPreserved).toBe(true);
}, 180000);
