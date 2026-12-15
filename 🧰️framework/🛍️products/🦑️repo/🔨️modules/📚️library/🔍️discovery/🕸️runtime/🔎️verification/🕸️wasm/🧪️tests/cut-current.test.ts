import { expect, test } from "bun:test";
import { dirname, join, resolve } from "node:path";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { runtimeWasmObservationCurrentV1 } from "../../🟦️.ts";
import { runtimeWasmObservationAdmittedV1 } from "../🟦️.ts";


const root = resolve("wasm-cut-fixture"), digest = "a".repeat(64);
const file = (name: string) => ({ path: join(root, name), sha256: digest });
const raw = file("raw.wasm"), output = file("mounted/canvas.js");
const receipt = {
  version: 1 as const, kind: "wgpu-wasm" as const, profile: "prototype" as const,
  sourceCut: { root: join(root, "cut"), digest }, manifest: join(root, "Cargo.toml"),
  outputDirectory: join(root, "mounted"), builtAtMs: 1, observedAtMs: 2,
  owner: file("owner"), compiler: file("compiler"), raw,
  transformations: [{ kind: "wasm-bindgen" as const, tool: { ...file("bindgen"), version: "0.2.129" }, arguments: ["--target"], input: raw, outputs: [output] }],
  outputs: [output, file("mounted/canvas_bg.wasm")],
};
const physical = { checkpoint: async () => { throw Error("unexpected physical access"); } } as never;
const compiler = { buildDirectory: join(root, "build"), cargoHome: join(root, "cargo") };
const context = { root, codeRoot: root, profile: "prototype", manifest: receipt.manifest, workspaceManifest: receipt.manifest, outputDirectory: receipt.outputDirectory, owner: receipt.owner.path, physical, compilerCurrent: async () => true };

test("a cut-labelled receipt cannot enter ordinary live verification", async () => {
  expect(runtimeWasmObservationAdmittedV1(receipt)).toBe(true);
  expect(await runtimeWasmObservationCurrentV1(receipt, context)).toBeUndefined();
});

test("plain copied cut data cannot authorize prepared verification", async () => {
  const cut = { version: 1, sourceRoot: receipt.sourceCut.root, sourceDigest: digest };
  const sourceCut = { kind: "owned" as const, invocation: {} as never, cut, control: { signal: new AbortController().signal } as never, compiler };
  expect(await runtimeWasmObservationCurrentV1(receipt, { ...context, sourceCut })).toBeUndefined();
});

test("a live receipt is not accepted as a prepared cut and cancellation propagates", async () => {
  const cut = { version: 1, sourceRoot: receipt.sourceCut.root, sourceDigest: digest };
  const controller = new AbortController();
  const sourceCut = { kind: "owned" as const, invocation: {} as never, cut, control: { signal: controller.signal } as never, compiler };
  const { sourceCut: _identity, ...live } = receipt;
  expect(await runtimeWasmObservationCurrentV1(live, { ...context, sourceCut })).toBeUndefined();
  const reason = Error("original cancellation");
  controller.abort(reason);
  await expect(runtimeWasmObservationCurrentV1(receipt, { ...context, sourceCut })).rejects.toBe(reason);
  await expect(runtimeWasmObservationCurrentV1(live, { ...context, sourceCut })).rejects.toBe(reason);
});

test("the actual held Original reaches physical validation and retires its authority", async () => {
  const base = resolve(process.env.SEMIO_TEST_ARTIFACT_DIR!);
  mkdirSync(base, { recursive: true });
  const workspace = mkdtempSync(join(base, "wc-"));
  let state = "";
  for (const name of "qzxywv") {
    const candidate = join(dirname(base), name);
    try { mkdirSync(candidate); state = candidate; break; }
    catch (error) { if ((error as NodeJS.ErrnoException).code !== "EEXIST") throw error; }
  }
  if (!state) throw Error("No short ticket-owned fixture state directory available");
  const previousState = process.env.SEMIO_MACHINE_STATE_DIRECTORY;
  process.env.SEMIO_MACHINE_STATE_DIRECTORY = state;
  try {
    writeFileSync(join(workspace, "package.json"), "{}");
    const library = resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library");
    const routing = await import("@semio-tech/process/routing");
    const { createNativeBuildCallerCapabilitiesV1 } = await import(join(library, "🏗️build/📥️caller/🟦️.ts"));
    const { withOwnedPlaygroundSourceCutV1, requireOwnedPlaygroundSourceCutControlV1 } = await import(join(library, "🎛️commands/🛠️dev/📸️cut/🟦️.ts"));
    const { repositoryCachePartitionRootDataV1 } = await import(join(library, "⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts"));
    const { rendererWasmPublicationV1 } = await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🏗️compiler/🌐️wasm/📦️publication/🟦️.ts"));
    const argv = ["dev", "playground", "generation3d", "react", "prototype", "--source-cut"];
    const caps = createNativeBuildCallerCapabilitiesV1(workspace, argv, "nx", { SEMIO_BUILD_MODE: "prototype" });
    await routing.withScriptProcessEnvelope(routing.createScriptProcessEnvelope({ version: 1, owner: "test:wasm-cut", maximumElapsedMilliseconds: 30000 }, caps, Date.now()), async invocation => {
      let retired: unknown, retiredControl: unknown;
      const owner = join(workspace, "renderer/🏗️compiler/🌐️wasm/📜️script.ts");
      const component = "renderer/🧩️component/📦️packages/🦀️rust/Cargo.toml";
      await withOwnedPlaygroundSourceCutV1(workspace, invocation, argv, async (cut: { sourceRoot: string; sourceDigest: string }, control: unknown) => {
        retired = cut; retiredControl = control;
        expect(requireOwnedPlaygroundSourceCutControlV1(invocation, cut, control)).toBe(cut);
        const outputDirectory = rendererWasmPublicationV1(repositoryCachePartitionRootDataV1(workspace, "products"), { version: 1, owner: "renderer/📦️packages/🦀️rust", mode: "prototype", sourceDigest: cut.sourceDigest }).directory;
        const value = { ...receipt, sourceCut: { root: cut.sourceRoot, digest: cut.sourceDigest }, manifest: join(cut.sourceRoot, component), outputDirectory, owner: { ...receipt.owner, path: owner } };
        expect(runtimeWasmObservationAdmittedV1(value)).toBe(true);
        const selected = { ...context, root: workspace, codeRoot: workspace, manifest: join(workspace, component), workspaceManifest: join(workspace, "Cargo.toml"), outputDirectory, owner, sourceCut: { kind: "owned" as const, invocation, cut: cut as never, control: control as never, compiler } };
        await expect(runtimeWasmObservationCurrentV1(value, selected)).rejects.toThrow("unexpected physical access");
        expect(await runtimeWasmObservationCurrentV1({ ...value, sourceCut: { ...value.sourceCut, digest } }, selected)).toBeUndefined();
        expect(await runtimeWasmObservationCurrentV1(value, { ...selected, outputDirectory: join(workspace, "foreign") })).toBeUndefined();
      });
      expect(() => requireOwnedPlaygroundSourceCutControlV1(invocation, retired, retiredControl as never)).toThrow();
      expect(await runtimeWasmObservationCurrentV1(receipt, { ...context, sourceCut: { kind: "owned", invocation, cut: retired as never, control: retiredControl as never, compiler } })).toBeUndefined();
    });
  } finally {
    if (previousState === undefined) delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;
    else process.env.SEMIO_MACHINE_STATE_DIRECTORY = previousState;
    rmSync(workspace, { recursive: true, force: true });
    rmSync(state, { recursive: true, force: true });
  }
}, 30000);
