#!/usr/bin/env repo
import { withJavascriptDependencyStorageV1, retireJavascriptDependencyPreservationsV1, readJavascriptDependencyPreservationPresenceV1 } from "../⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🟦️.ts";
import { runTaxonomyCliWorkflow } from "../🧹️normalization/🎮️command-contract/🔁️workflow/🟦️.ts";
import { scriptCompilerAdmissionControlV1 } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import { buildBudgetMs } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/⏱️budget/🟦️.ts";
import { Script, ScriptRouter } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { runRepoScriptMain } from "../📦️packages/🟦️typescript/🏃️process/🟦️.ts";
import { isMainModuleV1 } from "../../../../../📦️packages/🟦️typescript/⚙️runtime/🏁️main/🟦️.ts";
import { refuseBuildV1, sayBuildV1 } from "../🏗️build/📖️texts/🟦️.ts";

/** 🧹️ Retires completed dependency capsules under the current Original writer and binding authority; the native `repo clean` runs it after every applied cleaning. */
class DependencyPreservationsScript extends Script {
  async run(): Promise<void> {
    const control = scriptCompilerAdmissionControlV1(this.invocation, "clean:dependency-preservations", buildBudgetMs());
    const presence = await readJavascriptDependencyPreservationPresenceV1(this.originalRoot, this.invocation, control);
    if (presence.state === "empty") { sayBuildV1("ace-cleanup.clean-dependency-preservations-retired-0-retained-0"); return; }
    const report = await withJavascriptDependencyStorageV1(this.originalRoot, this.invocation, control, (store, phase) => retireJavascriptDependencyPreservationsV1(this.originalRoot, store, phase));
    if (!report) throw refuseBuildV1("invalid","ace-cleanup.completed-dependency-preservation-retirement-required");
    sayBuildV1("ace-cleanup.clean-dependency-preservations-retired-retained-entries",{retiredCount:report.retired.length,retainedCount:report.retained.length,entries:String(report.entries)});
    for (const row of report.retained) console.log(`[clean] retained ${row.path}: ${row.reason}`);
  }
}

/** 🧬️ `clean taxonomy <inventory|plan|apply|verify>`: the taxonomy normalization workflow, which the native `repo clean` delegates here. */
export class TaxonomyScript extends Script {
  run(segments: string[]): void {
    runTaxonomyCliWorkflow(this.repoRoot, segments);
  }
}

const router = new ScriptRouter(import.meta.dirname).register("dependency-preservations", DependencyPreservationsScript).register("taxonomy", TaxonomyScript);

if (isMainModuleV1(import.meta.url)) await runRepoScriptMain(router, import.meta.url);
