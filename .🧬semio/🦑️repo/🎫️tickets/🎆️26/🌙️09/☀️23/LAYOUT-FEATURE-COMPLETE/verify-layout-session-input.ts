/** 🧪️ Exercises release session custody and compiler admission without launching a compiler. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { join } from "node:path";

const workspace = process.cwd();
const framework = join(workspace, "🧰️framework");
const library = join(framework, "🛍️products/🦑️repo/🔨️modules/📚️library");
const os = join(framework, "🛍️products/💻️os/🔨️modules");
const processPort = join(framework, "🔨️modules/🏃️process/📦️packages/🟦️typescript");
const { Script, ScriptRouter } = await import(join(processPort, "🧭️routing/🟦️.ts"));
const { scriptCompilerAdmissionControlV1 } = await import(join(processPort, "🏗️build/🎟️capacity/🟦️.ts"));
const { createBuildBootstrapCapabilitiesV1 } = await import(join(library, "🏗️build/📥️caller/📤️child/🟦️.ts"));
const { runWorkspaceScriptMain } = await import(join(library, "🚨️policy/🧭️entrypoints/🟦️.ts"));
const { issueRepositoryScriptProvidersV1 } = await import(join(library, "🏃️process/🔌️providers/🟦️.ts"));
const { withRepositoryCacheStoreV1 } = await import(join(library, "📦️packages/🟦️typescript/💾️storage/🟦️.ts"));
const { withViteCompilerCapacityV1, withViteArtifactInputsV1 } = await import(join(library, "⚡️caching/🌐️vite/📥️inputs/🟦️.ts"));
const { readPinnedPlaygroundSessionV1 } = await import(join(os, "🔌️plugin/📇️registry/🎮️playground/🧭️session/👓️reading/🟦️.ts"));

class Probe extends Script {
  async run(remaining: string[]): Promise<void> {
    const changed = remaining.length === 1 && remaining[0] === "--changed";
    assert.ok(remaining.length === 0 || changed);
    const control = scriptCompilerAdmissionControlV1(this.invocation, "layout:session-input-probe", 0);
    const pin = await readPinnedPlaygroundSessionV1(workspace, this.invocation, "layout", control);
    assert.equal(pin.digests.size, 3);
    await withRepositoryCacheStoreV1(workspace, "products", this.invocation, control, (store, storeControl) =>
      withViteCompilerCapacityV1({ store, control: storeControl, environment: store.environment }, async (_environment, compilerControl) => {
        const scope = { workspace, invocation: this.invocation, store, control: compilerControl, requests: [pin.request] };
        const expected = new Map(pin.digests);
        if (changed) expected.set("🎠️playgrounds.json", "0".repeat(64));
        await withViteArtifactInputsV1({ ...scope, expectedArtifactDigests: new Map([[pin.request.path, expected]]) }, async () => {
          assert.equal(changed, false, "A changed session reached the compiler callback");
          for (const [file, digest] of pin.digests) {
            const bytes = await readFile(join(pin.request.path, file));
            assert.equal(createHash("sha256").update(bytes).digest("hex"), digest);
          }
          console.log("Exact Layout session acquired under compiler capacity");
        });
      }));
  }
}

const args = process.argv.slice(2);
await runWorkspaceScriptMain(new ScriptRouter(workspace, workspace).register("verify", Probe), {
  freshCapabilities: async () => {
    issueRepositoryScriptProvidersV1(process.env);
    return createBuildBootstrapCapabilitiesV1(workspace, args, { ...process.env, SEMIO_BUILD_MODE: "release" });
  },
});
