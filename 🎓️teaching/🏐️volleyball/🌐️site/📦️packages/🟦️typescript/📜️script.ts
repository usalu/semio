#!/usr/bin/env repo
import { scriptCompilerAdmissionControlV1 } from "../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import { typecheckRepositoryProjectV1 } from "../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🏗️build/🟦️typescript/🟦️.ts";
import { createIssuedResourceControlV1 } from "../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import { BundleScript, ScriptRouter, receiveScriptProcessInvocation, runScriptMain, scriptInvocationBudget } from "../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { resolveTestLevel } from "../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🎚️budget/🟦️.ts";
import { buildBudgetMs } from "../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/⏱️budget/🟦️.ts";
import { buildViteArtifact, playgroundDevPortString, playgroundPortEnv, runViteBunxDev, withViteArtifactV1 } from "../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🎮️playground/🟦️.ts";
import { runVitest } from "../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🧪️testing/🧪️vitest/🟦️.ts";
import { resolve } from "node:path";
import { readNativeCallerAuthorityV1 } from "../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import { stageVolleyballRelease } from "../../🚀️deploy/🟦️.ts";
import { productionVerification } from "../../🚀️deploy/🎭️production/🟦️.ts";
/** 🏐️ Repository task router for the volleyball teaching site. */

const VITE_CONFIG = "../../🏗️builder/🌐️vite/🟦️.ts";
const TEST_CONFIG = "../../🧪️tests/🎚️config/🟦️.ts";
const BROWSER_TEST_CONFIG = "../../🧪️tests/🎚️config/🎭️browser/🟦️.ts";
const HOST_KIND = "volleyball";
const SITE_OWNER = "volleyball:site";

/** 🌐️ `dev` and `dev-site` — the site's dev server on its fixed port; the site needs no backend, so both are one. */
class DevSiteScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    await runViteBunxDev(this.invocation, scriptCompilerAdmissionControlV1(this.invocation, "vite:entry", 0), this.root, segments, { runtimeChannels: [], config: VITE_CONFIG, portEnv: playgroundPortEnv(HOST_KIND), defaultPort: playgroundDevPortString(HOST_KIND), fixedPort: true });
  }
}

/** 🔨️ `build` — bundles the site into the products store under the mode of the original caller. */
class BuildScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    if (segments.length) throw new Error("Volleyball site build accepts no arguments");
    await buildViteArtifact({ workspace: this.repoRoot, root: this.root, config: resolve(this.root, VITE_CONFIG), owner: SITE_OWNER, invocation: this.invocation, control: scriptCompilerAdmissionControlV1(this.invocation, "vite:volleyball-site", 0), signal: this.invocation.control.signal, timeoutMs: scriptInvocationBudget(this.invocation, buildBudgetMs(process.env)) });
  }
}

/** 🚚️ Stages the verified release artifact for a static host. */
class StageReleaseScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    if (segments.length) throw Error("Release staging accepts no arguments");
    if (readNativeCallerAuthorityV1(this.invocation.capabilities).original.buildMode !== "release") throw Error("Release staging requires release mode");
    await withViteArtifactV1(this.repoRoot, "release", SITE_OWNER, this.invocation, scriptCompilerAdmissionControlV1(this.invocation, "vite:volleyball-site-reader", 0), async (artifact) => {
      await artifact.recheck();
      const output = resolve(this.root, "dist/release/site");
      stageVolleyballRelease(artifact.path, output, this.invocation.control.signal);
      console.log(`Staged volleyball release in ${output}`);
    });
  }
}

/** 🧪️ `test` — the site's own cases. */
class TestScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    const { rest } = resolveTestLevel(segments, "quick");
    await runVitest(this.root, ["--configLoader", "native", ...rest], TEST_CONFIG);
  }
}

/** 🎭️ Runs real-browser journeys with the repository's verified release artifact. */
class BrowserTestScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    const { rest } = resolveTestLevel(segments, "long");
    const control = scriptCompilerAdmissionControlV1(this.invocation, "vite:volleyball-site-reader", 0);
    await withViteArtifactV1(this.repoRoot, "release", SITE_OWNER, this.invocation, control, async (artifact) => {
      await artifact.recheck();
      process.env.TEACHING_VOLLEYBALL_ARTIFACT = artifact.path;
      delete process.env.TEACHING_VOLLEYBALL_URL;
      await runVitest(this.root, rest, BROWSER_TEST_CONFIG);
    });
  }
}

/** 🌐️ Runs the real-browser journeys against the canonical public deployment. */
class ProductionTestScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    const { rest } = resolveTestLevel(segments, "long");
    await productionVerification(process.env, () => runVitest(this.root, rest, BROWSER_TEST_CONFIG));
  }
}

/** 🪁️ `typecheck` — the site's entry, Vite configuration and this router against the compiler. */
class TypecheckScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    await typecheckRepositoryProjectV1({ workspace: this.repoRoot, invocation: this.invocation, control: createIssuedResourceControlV1(this.invocation, "typecheck:entry", 0), cwd: this.root, project: "tsconfig.json", owner: "volleyball-site:typescript", args: segments, timeoutMs: scriptInvocationBudget(this.invocation, buildBudgetMs(process.env)) });
  }
}

const router = new ScriptRouter(import.meta.dir).register("dev", DevSiteScript).register("dev-site", DevSiteScript).register("build", BuildScript).register("stage-release", StageReleaseScript).register("test", TestScript).register("test-browser", BrowserTestScript).register("test-production", ProductionTestScript).register("typecheck", TypecheckScript);

if (import.meta.main) await receiveScriptProcessInvocation(process.env, original => runScriptMain(router, { invocation: original }));
