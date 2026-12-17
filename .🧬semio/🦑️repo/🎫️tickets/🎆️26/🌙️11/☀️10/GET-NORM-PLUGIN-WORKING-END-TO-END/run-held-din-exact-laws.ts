#!/usr/bin/env repo
import { join, isAbsolute, resolve } from "node:path";
import { withExistingCheckoutSnapshotV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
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
class HeldDinExactLaws extends BundleScript {
  async run(segments: string[]): Promise<void> {
    if (segments.length !== 2 || !isAbsolute(segments[0]!) || resolve(segments[0]!) !== segments[0] || !/^[0-9a-f]{64}$/.test(segments[1]!)) throw Error("The held DIN law group requires its exact source root and digest");
    const control = scriptCompilerAdmissionControlV1(this.invocation, "din4108:exact-laws", 0);
    await withExistingCheckoutSnapshotV1(this.repoRoot, segments[0]!, control.signal, async snapshot => {
      if (snapshot.digest !== segments[1]) throw Error("The retained DIN checkout digest changed");
      const receipts = await runAdmittedExactCargoLawsV1({
      invocation: this.invocation,
      control,
      policy: configuredExactCargoLawPolicyV1(),
      cwd: snapshot.root,
      sourceRoot: snapshot.root,
      manifestPath: join(snapshot.root, manifest),
      cargoArgs: ["--locked"],
      groups,
      progress: ({ stage, package: name, law }) => console.error(JSON.stringify({ stage, package: name, law })),
    });
    const requested = groups.reduce((count, group) => count + group.laws.length, 0);
    const observed = receipts.reduce((count, receipt) => count + receipt.assertions, 0);
    if (observed !== requested) throw Error("The focused DIN run did not execute every requested law");
      console.log(JSON.stringify({ sourceRoot: snapshot.root, sourceDigest: snapshot.digest, receipts }));
    });
  }
}

await receiveScriptProcessInvocation(process.env, invocation =>
  runScriptMain(new ScriptRouter(import.meta.dirname).register("test", HeldDinExactLaws), { invocation })
);
