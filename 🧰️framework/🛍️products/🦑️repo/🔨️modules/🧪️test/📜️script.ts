#!/usr/bin/env repo
import { resolveTestLevel } from "../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🎚️budget/🟦️.ts";
//#region 🧲️Header

// 2026 Ueli Saluz <ueli@semio-tech.com>

// This program is free software: you can redistribute it and/or modify it under the terms of the GNU Lesser General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version. This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU Lesser General Public License for more details. You should have received a copy of the GNU Lesser General Public License along with this program.  If not, see <https://www.gnu.org/licenses/>.

// 🧪️ Router of the repository testing domain:
//   repo ./📜️script.ts <discover|contract|oracle|subject|parity|run|cases|report|clean|dependency|nx|doctor|acceptance> [args…]

//#endregion 🧲️Header

import { runMutationInventoryProviderChecksV1 } from "./🏭️inventory/🔌️providers/🧪️tests/🟦️.ts";
import { join,relative,sep } from "node:path";
import {workspaceCallerV1} from "../📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🧊️frozen-origin/🟦️.ts";
import { orchestratorBudgetOpts, runCmd, runRepoScriptMain } from "../📚️library/📦️packages/🟦️typescript/🏃️process/🟦️.ts";
import { Script, ScriptRouter,createIssuedResourceControlV1 } from "../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {withRepositoryTestArtifactsV1} from "./💾️storage/🟦️.ts";
import { OracleScript, ParityScript, SubjectScript } from "./⚖️parity/📋️orchestration/🟦️.ts";
import { ContractScript, DiscoverScript, RunScript } from "./🧾️contracts/📋️orchestration/🟦️.ts";
import { FixtureScript } from "./🧾️provenance/📋️orchestration/🟦️.ts";
import { GapScript, ManifestScript } from "./🧾️provenance/🏗️authoring/🟦️.ts";
import { DependencyScript } from "./🕸️dependencies/📋️orchestration/🟦️.ts";
import { DoctorScript, NxScript } from "./🩺️environment/📋️inspection/🟦️.ts";
import { InventoryScript } from "./🏭️inventory/📋️orchestration/🟦️.ts";
import { CleanScript, GcScript } from "./🧹️retention/📋️orchestration/🟦️.ts";
import { SchemaScript } from "./🧬️schema/📋️orchestration/🟦️.ts";
import { MatrixScript, ProbeScript } from "./📊️coverage/📋️orchestration/🟦️.ts";
import { MetricsScript, ReportScript } from "./📊️reporting/📋️orchestration/🟦️.ts";
import { AcceptanceScript } from "./🎯️acceptance/📋️orchestration/🚦️goal-gate/🟦️.ts";

/** 🧭️ Explicit full-fleet DSL conformance; never part of focused kernel test routing. */
class DslScript extends Script {
  run(segments: string[]): void {
    const { level, rest } = resolveTestLevel(segments);
    runCmd("repo", ["run", "@semio-tech/s-fixture-sweep-rs:test", "--skip-cache", "--", level, ...rest], { cwd: this.repoRoot, ...orchestratorBudgetOpts() });
  }
}

/** 📜️ `cases <owner> [quick|long|exhaustive] [--facet run|contract|oracle|subject|parity] [--case <slug>] [--scenario <expanded-id>] [selectors…]`: the one argument-driven test entry
 * of an owner's Nx test project. The level and facet are arguments, never separate targets; Nx caches every argument combination on its own. */
class CasesScript extends Script {
  async run(segments: string[]): Promise<void> {
    const [owner, ...rest] = segments, facets = { run: RunScript, contract: ContractScript, oracle: OracleScript, subject: SubjectScript, parity: ParityScript } as const;
    if (!owner || owner.startsWith("--")) throw new Error("cases <owner> [level] [--facet run|contract|oracle|subject|parity] [--case <slug>]");
    const flag = rest.indexOf("--facet"), facet = (flag === -1 ? "run" : rest[flag + 1]) as keyof typeof facets, remaining = flag === -1 ? rest : [...rest.slice(0, flag), ...rest.slice(flag + 2)];
    if (!Object.hasOwn(facets, facet)) throw new Error(`Unknown test facet ${facet}`);
    const scenarioIndex = remaining.indexOf("--scenario"), isScenarioValue = (index: number) => scenarioIndex >= 0 && index === scenarioIndex + 1;
    const level = remaining.find((segment, index) => !isScenarioValue(index) && ["fundamental", "quick", "long", "exhaustive"].includes(segment)), selectors = remaining.filter((segment, index) => isScenarioValue(index) || segment !== level);
    if (level) process.env.SEMIO_TEST_LEVEL = level;
    return new facets[facet](this.root, this.repoRoot, this.invocation).run([...(level && facet === "run" ? [level] : []), "--owner-root", owner, ...selectors]);
  }
}

/** 🧪️ Selects the suite, schema gate, portable command-composition source contract, or the payload-parity, history-gate or fault-notice gate lint corpus. */
class TestScript extends Script {
  async run(segments: string[]): Promise<void> {
    if (segments[0] === "schema") return new SchemaScript(this.root, this.repoRoot, this.invocation).run(segments.slice(1));
    if (segments[0] === "artifact-root-source") {
      if (segments.length !== 1) throw new Error("Expected test artifact-root-source");
      runCmd(process.execPath, ["test", join(import.meta.dirname, "🧪️tests", "🧾️artifact-root-source", "🟦️.ts")], { cwd: this.repoRoot, ...orchestratorBudgetOpts() });
      return;
    }
    if (segments[0] === "oracle-source-ownership") {
      if (segments.length !== 1) throw new Error("Expected test oracle-source-ownership");
      runCmd(process.execPath, ["test", join(import.meta.dirname, "🧪️tests", "🔮️oracle-source-ownership", "🟦️.ts")], { cwd: this.repoRoot, ...orchestratorBudgetOpts() });
      return;
    }
    if (segments[0] === "command-composition-source") {
      if (segments.length !== 1) throw new Error("Expected test command-composition-source");
      runCmd(process.execPath, ["test", join(import.meta.dirname, "🧪️tests", "🧱️command-composition-source", "🟦️.ts")], { cwd: this.repoRoot, ...orchestratorBudgetOpts() });
      return;
    }
    if (segments[0] === "mutation-payload-parity" || segments[0] === "mutation-history-gates" || segments[0] === "fault-notices-gate") {
      if (segments.length !== 1) throw new Error(`Expected test ${segments[0]}`);
      runCmd(process.execPath, ["test", `./${join(import.meta.dirname, "🧪️tests", `🧪️${segments[0]}`, "🟦️.ts").slice(this.repoRoot.length + 1)}`], { cwd: this.repoRoot, ...orchestratorBudgetOpts() });
      return;
    }
    return new RunScript(this.root, this.repoRoot, this.invocation).run(segments);
  }
}

export { policy } from "./⚖️policy/🧹️domain/🟦️.ts";
export const policyFile = "⚖️policy/🧹️domain/🟦️.ts";

const router = new ScriptRouter(import.meta.dirname)
  .register("discover", DiscoverScript)
  .register("dsl", DslScript)
  .register("contract", ContractScript)
  .register("oracle", OracleScript)
  .register("subject", SubjectScript)
  .register("parity", ParityScript)
  .register("run", RunScript)
  .register("cases", CasesScript)
  .register("test", TestScript)
  .register("schema", SchemaScript)
  .register("report", ReportScript)
  .register("clean", CleanScript)
  .register("dependency", DependencyScript)
  .register("metrics", MetricsScript)
  .register("repo", NxScript)
  .register("doctor", DoctorScript)
  .register("inventory", InventoryScript)
  .register("inventory-provider-check", class extends Script { run(args: string[]): void { if (args.length) throw new Error("inventory-provider-check accepts no overrides"); console.log(`mutation inventory provider: ${runMutationInventoryProviderChecksV1()} laws`); } })
  .register("fixture", FixtureScript)
  .register("probe", ProbeScript)
  .register("matrix", MatrixScript)
  .register("gc", GcScript)
  .register("gap", GapScript)
  .register("manifest", ManifestScript)
  .register("acceptance", AcceptanceScript);

await runRepoScriptMain(router, import.meta.url,{freshCapabilities:async argv=>{
  if(!["cases","run","test","oracle","subject","parity"].includes(argv[0]??""))return workspaceCallerV1(router.repoRoot,process.env);
  const {createNativeBuildCallerCapabilitiesV1}=await import("../📚️library/🏗️build/📥️caller/🟦️.ts");
  return createNativeBuildCallerCapabilitiesV1(router.repoRoot,["./"+relative(router.repoRoot,import.meta.path).split(sep).join("/"),...argv],"nx",process.env);
},beforeDispatch:async(argv,invocation)=>{await withRepositoryTestArtifactsV1(router.repoRoot,invocation,createIssuedResourceControlV1(invocation,"test:artifacts",0),()=>router.run([...argv],invocation),argv[0]==="clean"||argv[0]==="gc"?"exclusive":"shared");return true;}});
