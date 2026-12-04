#!/usr/bin/env repo
/** 🧭️ Repo CLI task router. */
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { runCanonicalGoTests } from "../../../../📚️library/📦️packages/🟦️typescript/🧪️testing/🟦️.ts";
import { runRepoScriptMain } from "../../../../📚️library/📦️packages/🟦️typescript/🏃️process/🟦️.ts";
import { BundleScript, ScriptRouter } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";

import { readEntityCatalog } from "../../../../../../../🔨️modules/🧬️schema/📦️packages/🟦️typescript/🏷️entity-kinds/📥️source/🟦️.ts";
import { writeGeneratedFileIfChanged } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🗂️files/🟦️.ts";
import { REFRESH_COMMAND, REPO_CLI_GO, repoEntityKindTarget } from "../../🏷️entity-kinds/📽️projection/🟦️.ts";
import { runTestScript, runPreviewEntityKindsScript } from "../../🧪️tests/🔬️typescript-package-commands/🟦️.ts";

/** ⏱️Default `test` MUST stay ≤30s — `-short` skips the `testing.Short()`-gated real-monorepo-scan tests in `main_test.go`; run `repo ./📜️script.ts test -- -run TestX` or drop `-short` for the full suite. */
class TestScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    await runTestScript({ root: this.root, repoRoot: this.repoRoot, invocation: this.invocation }, segments);
  }
}

class GenerateEntityKindsScript extends BundleScript {
  run(): void {
    const source = readEntityCatalog(this.repoRoot);
    const target = repoEntityKindTarget(this.repoRoot, source);
    writeGeneratedFileIfChanged(target.path, target.content);
    console.log(`Repo CLI entity kinds refreshed (${source.kinds.length} entries, sha256 ${source.sha256}).`);
  }
}

class PreviewEntityKindsScript extends BundleScript {
  async run(): Promise<void> {
    await runPreviewEntityKindsScript({ root: this.root, repoRoot: this.repoRoot, invocation: this.invocation });
  }
}

class CheckEntityKindsScript extends BundleScript {
  run(): void {
    const target = repoEntityKindTarget(this.repoRoot, readEntityCatalog(this.repoRoot));
    if (!existsSync(target.path) || readFileSync(target.path, "utf8") !== target.content) throw new Error(`Repo CLI entity kinds are stale; run ${REFRESH_COMMAND}`);
    console.log("Repo CLI entity kinds are fresh.");
  }
}

class TestEntityKindsScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    if (segments.length) throw new Error("test-entity-kinds accepts no arguments");
    const { proveRepoEntityKindsOwnership } = await import("../../🧪️tests/🏷️entity-kinds/🟦️.ts");
    proveRepoEntityKindsOwnership(this.repoRoot);
    await runCanonicalGoTests(join(this.repoRoot, REPO_CLI_GO), ["-short", "-count=1", "-v", "-run", "^TestAllEntityEmojisProjectsTheFrameworkCatalog$"], this.invocation, { env: { ...process.env, GOWORK: join(this.repoRoot, "go.work") }, packages: ["."] });
  }
}

const router = new ScriptRouter(import.meta.dirname).register("test", TestScript)
  .register("generate-entity-kinds", GenerateEntityKindsScript)
  .register("preview-generated", PreviewEntityKindsScript)
  .register("check-entity-kinds", CheckEntityKindsScript)
  .register("test-entity-kinds", TestEntityKindsScript);

await runRepoScriptMain(router, import.meta.url);
