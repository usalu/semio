import { join } from "node:path";
import { runDependencyVerification } from "../../../🕸️dependencies/⚖️truth/🟦️.ts";
import { orchestratorBudgetOpts, runCmd } from "../../../🏃️process/🟦️.ts";
import { semioBuildParallelFlag } from "../../../🏃️process/🌿️environment/🟦️.ts";
import { canonicalArchitectureEnvironment } from "../../../⚡️caching/🦀️cargo/🟦️.ts";
import { repoTaxonomy } from "../../../🧹️normalization/🔣️taxonomy/🏷️filenames/🟦️.ts";
import { checkStorybookFreshness } from "../🎨️storybook-freshness/🟦️.ts";
import { policyIndexedGeneratedOutputBreaches } from "../../../⚖️laws/📇️indexed-generated-output/🟦️.ts";
import { policyRawProcessSpawnBreaches } from "../../../⚖️laws/🚷️raw-process-spawn/🟦️.ts";
import { policyJsonDuplicateKeyBreaches } from "../../../⚖️laws/🔑️json-duplicate-keys/🟦️.ts";
import { packageExportBreachesV1 } from "../../../⚖️laws/📦️package-export-targets/🟦️.ts";
import { policyDocumentAppShapeBreaches, policyOsStateAuthorityBreaches } from "../../../⚖️laws/🧩️plugin-consistency/🚧️authority-bans/🟦️.ts";
import { policyStandardsCoverageBreaches, policyStandardSubsetVocabularyBreaches } from "../../../⚖️laws/🧩️plugin-consistency/🚪️artifact-io/🧾️standards/🟦️.ts";
import { policyHandcraftedSpecP3Breaches } from "../../../⚖️laws/🧩️plugin-consistency/✍️handcrafted-mutation/🟦️.ts";
import { policyArtifactSchemaBreaches } from "../../../🧬️schema/🗿️artifact/⚖️laws/📋️aggregate/🟦️.ts";
import { policyAppSchemaBreaches } from "../../../🧬️schema/🗺️surface/⚖️laws/📋️aggregate/🟦️.ts";
import { policyPackageLanguagePurityBreaches } from "../../../⚖️laws/🧩️plugin-consistency/🧼️clean-mechanism/🟦️.ts";
import { policyBannedNameStemBreaches, policyEmojiPrefixBreaches, policyPluginBuilderBreaches, policyPluginRootShapeBreaches } from "../../../⚖️laws/🧩️plugin-consistency/🗺️taxonomy-shape/🏷️naming/🟦️.ts";
import { policyModeCompletenessBreaches, policyWindowCompletenessBreaches } from "../../../⚖️laws/🧩️plugin-consistency/🗺️taxonomy-shape/🟦️.ts";
import { policyDiscoverCrateDirs } from "../../../⚖️laws/🧩️plugin-consistency/🏛️foundation/🟦️.ts";
import { policyApaBreaches } from "../../../⚖️laws/🧩️plugin-consistency/🔌️plugin-architecture/🟦️.ts";
import { policyInferenceFamilyBreaches } from "../../../🧬️schema/💡️inference/⚖️laws/📋️aggregate/🟦️.ts";
import { policyMutationOutcomeMergePolicyBreaches } from "../../../⚖️laws/🧩️plugin-consistency/🎯️mutation-outcome/📐️merge-policy-law/🟦️.ts";
import { policyHistoryClosureBreaches } from "../../../⚖️laws/🔬️interactivity-audit/🪣️tool-run-and-history/🟦️.ts";
import { VerifyToolJobLane } from "../🎯️tool-job-lane/🟦️.ts";
import { runtimeExecutableV1 } from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🏷️identity/🟦️.ts";
import {sayVerifyV1,refuseVerifyV1} from "../📖️texts/🟦️.ts";
import { runRootHygieneV1 } from "../🧹️root-hygiene/🟦️.ts";

/** 🏁️ Dependency-freeze, layering, canonical-architecture and whole-gate verification lanes. */
export abstract class VerifyGateLanes extends VerifyToolJobLane {
  /**
   * 🔒️ `verify dependencies` keeps the baseline ratchet and prints the all-ecosystem literal truth;
   * `summary`, `list`, `self-test`, and the red-until-zero `literal-external` mode are source-only.
   */
  protected runDependencyFreeze(args: string[]): void {
    runDependencyVerification(this.root, args, { jsLockParity: this.lanes.dependencyJsLockParitySelfTests, truth: this.lanes.dependencyTruthSelfTests });
  }

  /** 🧱️ Enforces dependency direction through the repository library's taxonomy-owned graph rule. */
  protected runLayering(segments: string[]): void {
    if (segments.length) throw refuseVerifyV1("usage","gates.expected-layering");
    runCmd("repo", ["run-many", "--projects=@semio-tech/repo-lib", "--targets=lint-dependency-direction,lint-rust-source-direction,lint-cargo-dependency-direction", "--skip-cache", ...semioBuildParallelFlag()], { cwd: this.root, ...orchestratorBudgetOpts() });
  }

  /** 📦️ Fails when a tracked package.json `exports` target (neither a pattern nor generated output) names a file that does not exist: the missing target breaks every importer at load time. */
  protected runPackageExportTargets(): void {
    sayVerifyV1("gates.package-export-targets");
    const breaches = packageExportBreachesV1(this.root);
    if (breaches.length === 0) return;
    for (const breach of breaches) console.error(`[verify] package-export-target: ${breach}`);
    throw refuseVerifyV1("breach", "gates.package-export-target-breach", { breaches: breaches.length });
  }

  /** 🏛️ Executes architecture contract checks contributed by their owning build projects. */
  protected runCanonicalArchitecture(): void {
    sayVerifyV1("gates.canonical-architecture-checking-owner-contributed");
    runCmd("repo", ["run-many", "--targets=canonical-architecture", "--exclude=workspace", "--skip-cache", ...semioBuildParallelFlag()], {
      cwd: this.root,
      ...orchestratorBudgetOpts(canonicalArchitectureEnvironment(this.root, process.env)),
    });
  }

  protected async runGate(): Promise<void> {
    this.runCanonicalArchitecture();
    sayVerifyV1("gates.dependency-direction");
    this.runLayering([]);
    sayVerifyV1("gates.generated-catalog-freshness");
    runCmd("repo", ["run", "@semio-tech/plugin-registry:check"], { cwd: this.root, ...orchestratorBudgetOpts() });
    sayVerifyV1("gates.region-host-contract-script-lints");
    runCmd("repo", ["run", "@semio-tech/framework-renderer-react:lint"], { cwd: this.root, ...orchestratorBudgetOpts() });
    runCmd("repo", ["run", "@semio-tech/framework-os-dev:plugin", "lint"], { cwd: this.root, ...orchestratorBudgetOpts() });
    runCmd("repo", ["run", "@semio-tech/repo-lib:lint-styling-pixels"], { cwd: this.root, ...orchestratorBudgetOpts() });
    sayVerifyV1("gates.framework-owned-schema-binding-freshness");
    runCmd("repo", ["run", "@semio-tech/framework-rs:check"], { cwd: this.root, ...orchestratorBudgetOpts() });
    sayVerifyV1("gates.schema-parser-projection-freshness");
    runCmd("repo", ["run", "repo-schema-commands:schema-parsers-check"], { cwd: this.root, ...orchestratorBudgetOpts() });
    sayVerifyV1("gates.ui-locale-terminology-axes-freshness");
    runCmd("repo", ["run", "@semio-tech/ui-rs:check"], { cwd: this.root, ...orchestratorBudgetOpts() });
    sayVerifyV1("gates.chrome-i18n-literal-scan");
    runCmd("repo", ["run", "@semio-tech/repo-lib:check-chrome-i18n"], { cwd: this.root, ...orchestratorBudgetOpts() });
    sayVerifyV1("gates.typescript-javascript-dependency-direction");
    this.runLayering([]);
    sayVerifyV1("gates.owner-root-test-taxonomy-and");
    {
      const domain = String(repoTaxonomy(this.root).testDomainPath ?? "");
      if (domain !== "") runCmd(runtimeExecutableV1(), [join(this.root, domain, "📜️script.ts"), "contract"], { cwd: join(this.root, domain), ...orchestratorBudgetOpts() });
    }
    sayVerifyV1("gates.storybook-scope-freshness");
    await checkStorybookFreshness(this.root);
    sayVerifyV1("gates.indexed-generated-output");
    {
      const generatedBreaches = policyIndexedGeneratedOutputBreaches(this.root);
      if (generatedBreaches.length > 0) {
        for (const b of generatedBreaches) {
          console.error(`[verify] ${b.kind}: ${b.summary}`);
        }
        throw refuseVerifyV1("breach","gates.indexed-generated-output-breach",{breaches:generatedBreaches.length});
      }
    }
    runRootHygieneV1(this.root);
    sayVerifyV1("gates.raw-process-spawns");
    {
      const spawnBreaches = policyRawProcessSpawnBreaches(this.root);
      if (spawnBreaches.length > 0) {
        for (const b of spawnBreaches) {
          console.error(`[verify] ${b.kind}: ${b.summary}`);
        }
        throw refuseVerifyV1("breach","gates.raw-process-spawn-breach",{breaches:spawnBreaches.length});
      }
    }
    this.runPackageExportTargets();
    sayVerifyV1("gates.json-duplicate-keys");
    {
      const duplicateKeyBreaches = policyJsonDuplicateKeyBreaches(this.root);
      if (duplicateKeyBreaches.length > 0) {
        for (const b of duplicateKeyBreaches) {
          console.error(`[verify] ${b.kind}: ${b.summary}`);
        }
        throw refuseVerifyV1("breach","gates.json-duplicate-key-breach",{breaches:duplicateKeyBreaches.length});
      }
    }
    sayVerifyV1("gates.os-exclusive-state-authority-policies");
    {
      const osBreaches = [
        ...policyOsStateAuthorityBreaches(this.root),
        ...policyDocumentAppShapeBreaches(this.root),
      ];
      if (osBreaches.length > 0) {
        for (const b of osBreaches) {
          console.error(`[verify] ${b.kind}: ${b.summary}`);
        }
        throw refuseVerifyV1("breach","gates.os-exclusive-state-authority-policy",{breaches:osBreaches.length});
      }
    }
    sayVerifyV1("gates.standards-subsets-vocabulary");
    {
      const subsetVocabBreaches = [
        ...policyStandardsCoverageBreaches(this.root),
        ...policyStandardSubsetVocabularyBreaches(this.root),
      ].filter((b) => b.priority === "high");
      if (subsetVocabBreaches.length > 0) {
        for (const b of subsetVocabBreaches) {
          console.error(`[verify] ${b.kind}: ${b.summary}`);
        }
        throw refuseVerifyV1("breach","gates.standards-subsets-vocabulary-policy-breach",{breaches:subsetVocabBreaches.length});
      }
    }
    sayVerifyV1("gates.handcrafted-grammar-p3-m4-policies");
    {
      const handcraftedBreaches = policyHandcraftedSpecP3Breaches(this.root);
      if (handcraftedBreaches.length > 0) {
        for (const b of handcraftedBreaches) {
          console.error(`[verify] ${b.kind}: ${b.summary}`);
        }
        throw refuseVerifyV1("breach","gates.handcrafted-grammar-p3-m4-policy",{breaches:handcraftedBreaches.length});
      }
    }
    sayVerifyV1("gates.artifact-schema-facet-policies");
    {
      const artifactSchemaBreaches = policyArtifactSchemaBreaches(this.root);
      if (artifactSchemaBreaches.length > 0) {
        for (const b of artifactSchemaBreaches) {
          console.error(`[verify] ${b.kind}: ${b.summary}`);
        }
        throw refuseVerifyV1("breach","gates.artifact-schema-policy-breach",{breaches:artifactSchemaBreaches.length});
      }
    }
    sayVerifyV1("gates.app-schema-facet-policies");
    {
      const appSchemaBreaches = policyAppSchemaBreaches(this.root);
      if (appSchemaBreaches.length > 0) {
        for (const b of appSchemaBreaches) {
          console.error(`[verify] ${b.kind}: ${b.summary}`);
        }
        throw refuseVerifyV1("breach","gates.app-schema-policy-breach",{breaches:appSchemaBreaches.length});
      }
    }
    sayVerifyV1("gates.build-owner-registry");
    this.runBuildOwners([]);
    sayVerifyV1("gates.zero-touch-closures");
    this.runZeroTouch([]);
    sayVerifyV1("gates.package-language-purity");
    {
      const packagePurityBreaches = policyPackageLanguagePurityBreaches(this.root).filter((b) => b.priority === "high");
      if (packagePurityBreaches.length > 0) {
        for (const b of packagePurityBreaches) {
          console.error(`[verify] ${b.kind}: ${b.summary}`);
        }
        throw refuseVerifyV1("breach","gates.package-language-purity-breach",{breaches:packagePurityBreaches.length});
      }
    }
    sayVerifyV1("gates.dissolve-core-plugin-root-policies");
    {
      const dissolveBreaches = [
        ...policyBannedNameStemBreaches(this.root),
        ...policyEmojiPrefixBreaches(this.root),
        ...policyPluginRootShapeBreaches(this.root),
        ...policyPluginBuilderBreaches(this.root, policyDiscoverCrateDirs(this.root)),
        ...policyApaBreaches(this.root),
        ...policyInferenceFamilyBreaches(this.root),
      ].filter((b) => b.priority === "high");
      if (dissolveBreaches.length > 0) {
        for (const b of dissolveBreaches) {
          console.error(`[verify] ${b.kind}: ${b.summary}`);
        }
        throw refuseVerifyV1("breach","gates.dissolve-core-plugin-root-policy",{breaches:dissolveBreaches.length});
      }
    }
    sayVerifyV1("gates.window-capability-taxonomy");
    {
      const crateDirs = policyDiscoverCrateDirs(this.root);
      const windowBreaches = [...policyWindowCompletenessBreaches(this.root, crateDirs), ...policyModeCompletenessBreaches(this.root, crateDirs)];
      if (windowBreaches.length > 0) {
        for (const breach of windowBreaches) console.error(`[verify] ${breach.kind}: ${breach.summary}`);
        throw refuseVerifyV1("breach","gates.window-mode-capability-taxonomy-breach",{breaches:windowBreaches.length});
      }
    }
    sayVerifyV1("gates.mutation-outcome-merge-policy-law");
    {
      const mutationOutcomeBreaches = policyMutationOutcomeMergePolicyBreaches(this.root).filter((b) => b.priority === "high");
      if (mutationOutcomeBreaches.length > 0) {
        for (const b of mutationOutcomeBreaches) {
          console.error(`[verify] ${b.kind}: ${b.summary}`);
        }
        throw refuseVerifyV1("breach","gates.mutation-outcome-merge-policy-law-2",{breaches:mutationOutcomeBreaches.length});
      }
    }
    sayVerifyV1("gates.history-closure");
    {
      if (this.lanes.historyClosurePolicySelfTests() === 0) throw refuseVerifyV1("failed","gates.history-closure-self-test-executed");
      const historyClosureBreaches = policyHistoryClosureBreaches(this.root);
      if (historyClosureBreaches.length > 0) {
        for (const breach of historyClosureBreaches) console.error(`[verify] ${breach.kind}: ${breach.summary}`);
        throw refuseVerifyV1("breach","gates.history-closure-breach",{breaches:historyClosureBreaches.length});
      }
    }
    sayVerifyV1("gates.dsl-fixture-laws");
    // Quick level here: the full repo-wide sweep (parse→print→reparse fixpoint, canonicalize
    // idempotence over every real 📚️examples fixture — @semio-tech/s-fixture-sweep-rs) runs at
    // `test dsl`/`test dsl exhaustive`; the gate only needs the engine crates' own quick-level unit tests.
    runCmd("repo", ["run-many", "--targets=test", "--projects=@semio-tech/dsl-rs,@semio-tech/dsl-schema-rs,@semio-tech/dsl-derive-rs", ...semioBuildParallelFlag(), "--", "quick"], {
      cwd: this.root,
      ...orchestratorBudgetOpts(),
    });
    // 🌐️ Cross-target compile coverage — the ONLY thing in this repo that compiles
    // `#[cfg(target_arch = "wasm32")]` code. Native `cargo check`/`cargo test` skip those blocks
    // entirely, so a signature change can leave the wasm bindings broken behind a fully green
    // native build AND a green test suite; that is exactly how `🎭️actor`'s `🦀️.rs` sat with an
    // E0308 until MICROKERNEL-POOLED-ACTOR-PLUGIN-RUNTIME's Z1 ran clippy against the real triple.
    // Scoped to the actor kernel because it is small, fast, purity-critical, and the one crate whose
    // wasm glue every renderer depends on — the fleet-wide wasip2/native sweeps stay opt-in via
    // `verify rust-warnings --target <triple>`, which is far too slow for a pre-close gate.
    sayVerifyV1("gates.actor-kernel-wasm32-bindings");
    await this.runRustWarnings(["--target", "wasm32-unknown-unknown"]);
    sayVerifyV1("gates.gate-passed");
  }
}
