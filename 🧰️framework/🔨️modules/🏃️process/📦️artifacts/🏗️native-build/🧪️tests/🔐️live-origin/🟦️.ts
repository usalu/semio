import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { CargoProvenanceSessionV1, buildCargoArtifacts, recheckCargoLiveOriginV1, withCapturedCargoArtifactsTaskV1 } from "../../🟦️.ts";
import { publishedCargoArtifactDirectoryV1 } from "../../📤️published/🟦️.ts";
import { captureCheckoutSnapshotV1 } from "../../../../🏗️build/📸️checkout-snapshot/🟦️.ts";
import { createScriptProcessEnvelope, withScriptProcessEnvelope } from "../../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import { lawBuildOptionsV1, lawCompilerConfigurationV1, withIssuedLawStorageV1 } from "../🦀️cargo/🟦️.ts";
import fixture from "./🔣️.json" with { type: "json" };

test("live Cargo origin authority cannot be forged", async () => {
  await expect(recheckCargoLiveOriginV1({} as never, {} as never, "0".repeat(64))).rejects.toThrow("Actual compiler source-origin proof and receipt required");
  expect(() => new CargoProvenanceSessionV1({ invocation: () => { throw Error("unused"); }, recheck: async () => {} }, undefined, undefined, undefined, {} as never)).toThrow("Actual Cargo live source authority required");
});

test("actual Cargo snapshot receipt proves live source and rejects publication drift", async () => {
  const envelope = createScriptProcessEnvelope({ version: 1, owner: "live-origin-law", maximumElapsedMilliseconds: 0 }, {}, Date.now());
  let driftInjected = false, originalPreserved = false, driftReason = "";
  await expect(withScriptProcessEnvelope(envelope, invocation => withIssuedLawStorageV1(invocation, new AbortController().signal, async (held, control) => {
    const live = join(held.root, "w"), source = join(live, "src", "main.rs");
    mkdirSync(join(live, "src"), { recursive: true });
    writeFileSync(join(live, "Cargo.toml"), fixture.manifest);
    writeFileSync(join(live, "Cargo.lock"), fixture.lock);
    writeFileSync(source, fixture.source);
    const snapshot = await captureCheckoutSnapshotV1({ workspace: live, state: join(held.root, "s"), entries: ["Cargo.toml", "Cargo.lock", "src"], environment: { ...process.env, SEMIO_LANGUAGE: "en" } });
    const manifest = join(snapshot.root, "Cargo.toml"), policy = { version: 1 as const, mode: "prototype" as const, cwd: snapshot.root, buildDirectory: join(held.root, "b"), leaseDirectory: join(held.root, "l"), captureDirectory: join(held.root, "c"), compilerConfiguration: lawCompilerConfigurationV1(held.root), budgetMs: 120000 };
    let published = "", digest = "";
    const consume = (capture: Parameters<typeof withCapturedCargoArtifactsTaskV1>[0]) => withCapturedCargoArtifactsTaskV1(capture, async view => {
      expect(view.liveOrigin).toBeDefined();
      expect(createHash("sha256").update(view.observation).digest("hex")).toBe(view.observationSha256);
      await recheckCargoLiveOriginV1(view.liveOrigin!, control, view.observationSha256);
      await expect(recheckCargoLiveOriginV1(view.liveOrigin!, control, "0".repeat(64))).rejects.toThrow();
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
