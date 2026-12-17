#!/usr/bin/env repo
import { join } from "node:path";
import {confirmRepairedInputs} from "./norm-cargo-source-checkpoints.ts";
import { BundleScript, receiveScriptProcessInvocation, runScriptMain, ScriptRouter } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { configuredExactCargoLawPolicyV1, type ExactCargoLawGroup } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🧪️testing/🦀️cargo/🎯️exact/🟦️.ts";
import { runAdmittedExactCargoLawsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🦀️cargo/🟦️.ts";
import { scriptCompilerAdmissionControlV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";

const manifest = "✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/Cargo.toml";
const groups: readonly ExactCargoLawGroup[] = [
  {
    package: "semio-s-artifact-norm-din4108-inferences",
    target: { kind: "lib" },
    laws: [
      "compliance_report_tests::native_json_receiver_ready_transition_requires_funded_action",
      "compliance_report_tests::native_json_arm_post_survives_interrupted_reply_and_denied_first_advance",
      "compliance_report_tests::empty_zone_admission_requires_current_snapshot_issuer",
    ],
  },
  {
    package: "semio-s-artifact-norm-din4108-editor",
    target: { kind: "lib" },
    laws: [
      "evaluation_work_tests::funded_selected_empty_zone_evaluation_replaces_the_committed_window_memo",
      "evaluation_work_tests::funded_selected_evaluation_replaces_the_committed_window_memo",
      "evaluation_work::observed_failure::tests::paid_observed_failure_retains_all_original_causes",
    ],
  },
];

/** 🧪️ Runs the DIN receiving laws with the repository's mounted compiler provider. */
class MountedDinExactLaws extends BundleScript {
  async run(segments: string[]): Promise<void> {
    if (segments.length) throw Error("The focused DIN law group takes no arguments");
    await confirmRepairedInputs(this.repoRoot);
    const control = scriptCompilerAdmissionControlV1(this.invocation, "din4108:exact-laws", 0);
    const receipts = await runAdmittedExactCargoLawsV1({
      invocation: this.invocation,
      control,
      policy: configuredExactCargoLawPolicyV1(),
      cwd: this.repoRoot,
      manifestPath: join(this.repoRoot, manifest),
      groups,
      progress: ({ stage, package: name, law }) => console.error(JSON.stringify({ stage, package: name, law })),
    });
    const requested = groups.reduce((count, group) => count + group.laws.length, 0);
    const observed = receipts.reduce((count, receipt) => count + receipt.assertions, 0);
    if (observed !== requested) throw Error("The focused DIN run did not execute every requested law");
    console.log(JSON.stringify({ receipts }));
  }
}

await receiveScriptProcessInvocation(process.env, invocation =>
  runScriptMain(new ScriptRouter(import.meta.dirname).register("test", MountedDinExactLaws), { invocation })
);
