import { withJavascriptDependencyStorageV1, retireJavascriptDependencyPreservationsV1, readJavascriptDependencyPreservationPresenceV1 } from "../⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🟦️.ts";
import { scriptCompilerAdmissionControlV1 } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import { buildBudgetMs } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/⏱️budget/🟦️.ts";
import { Script } from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { refuseBuildV1, sayBuildV1 } from "../🏗️build/📖️texts/🟦️.ts";
import { requirePreservationRequestV1 } from "./♻️admission.ts";

/** 🧹️ Retires dependency preservation capsules under the issued workspace Original. */
export class DependencyPreservationsScript extends Script {
  async run(segments: string[]): Promise<void> {
    requirePreservationRequestV1(this.invocation, this.implementationRoot, segments);
    const control = scriptCompilerAdmissionControlV1(this.invocation, "clean:dependency-preservations", buildBudgetMs());
    const presence = await readJavascriptDependencyPreservationPresenceV1(this.originalRoot, this.invocation, control);
    if (presence.state === "empty") { sayBuildV1("ace-cleanup.clean-dependency-preservations-retired-0-retained-0"); return; }
    const report = await withJavascriptDependencyStorageV1(this.originalRoot, this.invocation, control, (store, phase) => retireJavascriptDependencyPreservationsV1(this.originalRoot, store, phase));
    if (!report) throw refuseBuildV1("invalid","ace-cleanup.completed-dependency-preservation-retirement-required");
    sayBuildV1("ace-cleanup.clean-dependency-preservations-retired-retained-entries",{retiredCount:report.retired.length,retainedCount:report.retained.length,entries:String(report.entries)});
    for (const row of report.retained) console.log(`[clean] retained ${row.path}: ${row.reason}`);
  }
}
