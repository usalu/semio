
import { receiveScriptProcessInvocation } from "../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { BundleScript, ScriptRouter } from "../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { PLAY_HOST } from "../🧩️runtime/📇️catalog/🟦️.ts";
import { publishPlayPageCohortV1 } from "./📄pages/📦️publication/🟦️.ts";
import { runExportScript } from "./📄pages/📦️publication/📤️export/🟦️.ts";
import { runBuildScript, runMapTilesScript, runBundleSiteScript, runVerifyScript, runAcceptReleaseNormsScript } from "./🟦️.ts";

/** 🚀️ `build`: the thin final task of the play release graph. The 14 release jobs (descriptor emitter, native transpiler, fonts, browser support, canvas runtime assets, the wasm engines, map tiles, the Vite bundle, the Stdio catalog definition) and the 28 component Cargo passes (one per component workspace: describe, transpile, `wasm-opt`, module probe and publication of its plugin and extension components) are graph tasks of the play project that this target depends on (`metadata.semio.release.jobs[].task` and `passes[].task`), so the scheduler places them on any worker and restores their outputs from the remote cache; the build driver only compiles what no task realises (nothing, for the release as declared) and the pages assembly publishes the cohort. The pipeline is declared in this project's `build` target metadata.
 * @see ../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts
 * @see ../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts */
class BuildScript extends BundleScript {
  async run(args: string[]): Promise<void> {
    await runBuildScript({ root: this.root, repoRoot: this.repoRoot, invocation: this.invocation }, args);
  }
}

/** 🗺️ `map-tiles`: prefetches the map tiles the bundle embeds (network-bound). */
class MapTilesScript extends BundleScript {
  async run(args: string[]): Promise<void> {
    await runMapTilesScript({ root: this.root, repoRoot: this.repoRoot, invocation: this.invocation }, args);
  }
}

/** 🌐️ `bundle`: the Vite site bundle into `dist/site`. It reads the generated catalog and the wasm-bindgen engines but no compiled component, so it is a graph task that
 * depends on the engine tasks and not on the component passes; the runtime modules are bound at pages assembly. */
class BundleSiteScript extends BundleScript {
  async run(args: string[]): Promise<void> {
    await runBundleSiteScript({ root: this.root, repoRoot: this.repoRoot, invocation: this.invocation }, args);
  }
}

/** 📄️ `pages`: binds the runtime modules, browser support and fonts into the bundled site with the module catalog, then splits it into the CDN pages. */
class PagesScript extends BundleScript {
  async run(args: string[]): Promise<void> {
    if (args.length) throw new Error("pages accepts no arguments");
    await publishPlayPageCohortV1(this.repoRoot,this.invocation,PLAY_HOST);
  }
}

/** ⚖️ `verify`: the release gate over the published pages — the generated catalog equals a refusing render of the committed descriptors, and every module
 * page file is exactly the one the module catalog binds. */
class VerifyScript extends BundleScript {
  async run(args: string[]): Promise<void> {
    await runVerifyScript({ root: this.root, repoRoot: this.repoRoot, invocation: this.invocation }, args);
  }
}

/** 📤️ `export`: copies the verified release cohort byte for byte into a plain CDN folder (default `dist/cdn`, or the one folder argument) with `🔣️cohort.json` and the CDN rules `🔣️cdn.json`. */
class ExportScript extends BundleScript {
  async run(args: string[]): Promise<void> {
    await runExportScript({ repoRoot: this.repoRoot, invocation: this.invocation }, args);
  }
}

/** 🏁️ `accept-release-norms`: builds and publishes the release, verifies it and runs every Norm browser route against exactly that cohort, all under one captured source snapshot. */
class AcceptReleaseNormsScript extends BundleScript {
  async run(args: string[]): Promise<void> {
    await runAcceptReleaseNormsScript({ root: this.root, repoRoot: this.repoRoot, invocation: this.invocation }, args);
  }
}

const router = new ScriptRouter(import.meta.dir).register("build", BuildScript).register("map-tiles", MapTilesScript).register("bundle", BundleSiteScript).register("pages", PagesScript).register("verify", VerifyScript).register("export", ExportScript).register("accept-release-norms", AcceptReleaseNormsScript);
if (import.meta.main) await receiveScriptProcessInvocation(process.env, original => (router).run(process.argv.slice(2), original));
