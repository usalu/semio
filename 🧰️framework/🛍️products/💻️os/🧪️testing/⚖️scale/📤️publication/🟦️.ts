/** 🧩️ Semantic scale fixture publication owner: the preview protocol is answered by the native `repo scale-fixture preview` verb. */

import { spawnSync } from "node:child_process";
import { BundleScript } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";

/** 🧾️ Emits the canonical scale-fixture output protocol by delegating to the native renderer. */
class ScaleFixturePreviewGeneratedScript extends BundleScript {
  run(segments: string[]): void {
    const run = spawnSync(process.env.SEMIO_REPO_BINARY ?? "repo", ["scale-fixture", "preview", ...segments], { cwd: this.repoRoot, stdio: "inherit" });
    if (run.status !== 0) throw new Error(`repo scale-fixture preview exited with ${run.status ?? run.error}`);
  }
}

export { ScaleFixturePreviewGeneratedScript };
