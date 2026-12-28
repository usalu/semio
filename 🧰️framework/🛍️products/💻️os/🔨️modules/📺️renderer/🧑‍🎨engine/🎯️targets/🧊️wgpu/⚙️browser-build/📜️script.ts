#!/usr/bin/env repo
import { receiveScriptProcessInvocation } from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { join, resolve } from "node:path";
import { writeGeneratedFileIfChanged } from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🗂️files/🟦️.ts";
import { BundleScript, ScriptRouter } from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { assertGeneratedSources, readSourceInputContract } from "../../../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📇️inventory/🟨️.mjs";
import { renderBrowserBoot } from "./🟦️.ts";
import { isMainModuleV1 } from "../../../../../../../../🔨️modules/⚙️runtime/🏁️main/🟦️.ts";

/** 🚀️ Materializes the browser boot bundle after the build tool prepares its generated data inputs. */
export class GenerateBrowserBootScript extends BundleScript {
  protected readonly entry: "browser-boot" | "renderer-boot" = "browser-boot";
  async run(args: string[]): Promise<void> {
    if (args.length) throw new Error("Browser boot generation accepts no arguments");
    assertGeneratedSources(readSourceInputContract(join(import.meta.dirname, "🔣️.json")), this.repoRoot);
    const artifact = await renderBrowserBoot(this.root, this.repoRoot, this.entry);
    writeGeneratedFileIfChanged(artifact.path, artifact.content);
    console.log("framework-renderer-wgpu: generated " + this.entry);
  }
}

/** 🪆️ Materializes the public embedded browser library through its exclusive producer. */
export class GenerateRendererBootScript extends GenerateBrowserBootScript {
  protected readonly entry = "renderer-boot" as const;
}

const router = new ScriptRouter(resolve(import.meta.dirname, "../📦️packages/🦀️rust"))
  .register("generate-browser-boot", GenerateBrowserBootScript)
  .register("generate-renderer-boot", GenerateRendererBootScript);
if (isMainModuleV1(import.meta.url)) await receiveScriptProcessInvocation(process.env, original => (router).run(process.argv.slice(2), original));
