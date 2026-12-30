#!/usr/bin/env repo
import { receiveScriptProcessInvocation } from "../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { resolveTestLevel } from "../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🎚️budget/🟦️.ts";
import { runRepositoryCargoTests } from "../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🦀️cargo/🟦️.ts";
import { BundleScript, ScriptRouter } from "../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { runScriptMain } from "../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import roster from "../../🧩️composition/🔣️.json" with { type: "json" };
import { runResultsWindowConfigSourceScript, runSurfaceRenderSourceScript, runComponentBudgetScript, runMutationLeafTaxonomyGenerateScript, runMutationLeafTaxonomyCheckScript } from "../../🧪️tests/🔬️rust-package-commands/🟦️.ts";

class TestScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    const { rest } = resolveTestLevel(segments);
    await runRepositoryCargoTests(roster.owners.map(({ id }) => `semio-hub-${id}`), this.repoRoot, this.invocation, rest);
  }
}

class ResultsWindowConfigSourceScript extends BundleScript {
  async run(): Promise<void> {
    await runResultsWindowConfigSourceScript({ root: this.root, repoRoot: this.repoRoot, invocation: this.invocation });
  }
}

class ResultsWindowConfigTestScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    const { rest } = resolveTestLevel(segments);
    await runRepositoryCargoTests(["semio-s-artifact-norm-contract"], this.repoRoot, this.invocation, ["--test", "config_mutation", ...rest]);
  }
}

class SurfaceRenderSourceScript extends BundleScript {
  async run(): Promise<void> {
    await runSurfaceRenderSourceScript({ root: this.root, repoRoot: this.repoRoot, invocation: this.invocation });
  }
}

/** ⚖️ Law: the shipped `wasm-release` component this plugin's `describe` verifies fits the admission bound with
 * norm's own headroom, and carries no `name` custom section — 55.9 % of the refused 2026-09-22
 * component was mangled symbol names, so their absence is what keeps the bound met. */
class ComponentBudgetScript extends BundleScript {
  async run(): Promise<void> {
    await runComponentBudgetScript({ root: this.root, repoRoot: this.repoRoot, invocation: this.invocation });
  }
}

class MutationLeafTaxonomyGenerateScript extends BundleScript {
  async run(): Promise<void> {
    await runMutationLeafTaxonomyGenerateScript({ root: this.root, repoRoot: this.repoRoot, invocation: this.invocation });
  }
}

class MutationLeafTaxonomyCheckScript extends BundleScript {
  async run(): Promise<void> {
    await runMutationLeafTaxonomyCheckScript({ root: this.root, repoRoot: this.repoRoot, invocation: this.invocation });
  }
}

const router = new ScriptRouter(import.meta.dir)
  .register("surface-render-source", SurfaceRenderSourceScript)
  .register("test", TestScript)
  .register("results-window-config-source", ResultsWindowConfigSourceScript)
  .register("results-window-config-test", ResultsWindowConfigTestScript)
  .register("component-budget-check", ComponentBudgetScript)
  .register("mutation-leaf-taxonomy-generate", MutationLeafTaxonomyGenerateScript)
  .register("mutation-leaf-taxonomy-check", MutationLeafTaxonomyCheckScript);

await receiveScriptProcessInvocation(process.env, original => runScriptMain(router, { invocation: original, defaultCommand: "test" }));
