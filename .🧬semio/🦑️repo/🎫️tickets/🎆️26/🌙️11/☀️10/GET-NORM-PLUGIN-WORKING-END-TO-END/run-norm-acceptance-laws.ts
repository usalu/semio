#!/usr/bin/env repo
import { createHash } from "node:crypto";
import { constants, createReadStream } from "node:fs";
import { copyFile, mkdir, readFile, rename, rm, stat } from "node:fs/promises";
import { basename, dirname, extname, isAbsolute, join } from "node:path";
import commandConfiguration from "../../../../../../../🧰️framework/⚙️configuration/🏃️process/🔣️.json" with { type: "json" };
import { BundleScript, receiveScriptProcessInvocation, runScriptMain, ScriptRouter } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { configuredExactCargoLawPolicyV1, type ExactCargoLawGroup } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🧪️testing/🦀️cargo/🎯️exact/🟦️.ts";
import { runAdmittedExactCargoLawsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🦀️cargo/🟦️.ts";
import { scriptCompilerAdmissionControlV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";

const selections = new Map<string, { manifest: string; group: ExactCargoLawGroup }>([
  ["din", {
    manifest: "✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/Cargo.toml",
    group: {
      package: "semio-s-artifact-norm-din4108-editor",
      target: { kind: "lib" },
      laws: [
        "selected_request_routes_only_supported_window_and_unit",
        "first_receive_diagnostic_keeps_source_and_window_separate",
        "funded_selected_evaluation_replaces_the_committed_window_memo",
        "funded_selected_empty_zone_evaluation_replaces_the_committed_window_memo",
        "cancellation::funded_selected_receiver_cancellation_preserves_the_committed_memo",
      ].map(law => "evaluation_work::evaluation_work_tests::" + law),
    },
  }],
  ["json-grammar-ownership", {
    manifest: "🧰️framework/🔨️modules/🎒️pack/🔤️json/🧱️core/📦️packages/🦀️rust/Cargo.toml",
    group: {
      package: "semio-framework-pack-json-core",
      target: { kind: "lib" },
      laws: [
        "grammar_allocation_limit_excludes_preexisting_local_ownership",
        "grammar_allocation_limit_excludes_preexisting_forwarded_ownership",
        "grammar_allocation_limit_refuses_oversized_child",
      ].map(law => "parser_and_grammar_cursor::" + law),
    },
  }],
  ["json-native-refusal", {
    manifest: "🧰️framework/🔨️modules/🎒️pack/🔤️json/📥️decode/🪪️native-input/📦️packages/🦀️rust/Cargo.toml",
    group: {
      package: "semio-framework-pack-json-native-input",
      target: { kind: "lib" },
      laws: ["parser_refusal_preserves_static_native_diagnostic"],
    },
  }],
  ["receiving-proof", {
    manifest: "🧰️framework/🔨️modules/🌱️value/🛬️decode/🧪️tests/📦️packages/🦀️rust/Cargo.toml",
    group: {
      package: "semio-framework-value-native-decoding-tests",
      target: { kind: "test", name: "retained_outcome" },
      laws: ["receiving_child_recovery_slot_fences_and_pays_each_handoff"],
    },
  }],
  ["scope-stock", {
    manifest: "🧰️framework/🔨️modules/🧵️job/📬️outcome/🪙️budget/📦️packages/🦀️rust/Cargo.toml",
    group: {
      package: "semio-framework-job-return-budget",
      target: { kind: "test", name: "scope-quote" },
      laws: [
        "pending_recovery_tops_up_only_control_and_preserves_its_frozen_body",
        "original_pending_recovery_funds_one_paid_caller_item",
      ],
    },
  }],
  ["retained-keys", {
    manifest: "🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/📦️packages/🦀️rust/Cargo.toml",
    group: {
      package: "semio-framework-replication-retained",
      target: { kind: "test", name: "retained-key-bytes" },
      laws: ["pair_vectors_and_incremental_chunk_steps", "paged_keys_advance_one_chunk_at_a_time"],
    },
  }],
  ["receiving", {
    manifest: "🧰️framework/🔨️modules/🧵️job/⏱️context/📦️packages/🦀️rust/Cargo.toml",
    group: {
      package: "semio-framework-job-context",
      target: { kind: "test", name: "original-native-progress" },
      cargoArgs: ["--features", "testkit"],
      laws: [
        "receiving_floor::typed_receiving_values_use_the_actual_original_scope_and_exact_quote",
        "receiving_floor::scoped_typed_observation_reports_actual_receipt_and_retains_refusal",
      ],
    },
  }],
]);

/** 🧾️ Preserves the verified native program while its diagnostic run owns the compiler lane. */
async function preserveDinExecutable(artifactDir: string): Promise<void> {
  const receipt = JSON.parse(await readFile(join(artifactDir, "executable.json"), "utf8")) as {
    package: string;
    path: string;
    sha256: string;
    byteLength: number;
  };
  if (receipt.package !== "semio-s-artifact-norm-din4108-editor" || !isAbsolute(receipt.path) ||
      !/^[a-f0-9]{64}$/.test(receipt.sha256) || (await stat(receipt.path)).size !== receipt.byteLength) {
    throw Error("The native run has no verified DIN executable");
  }
  const output = join(import.meta.dirname, "🗑️generated");
  const capture = basename(dirname(artifactDir)).replace(/^exact-cargo-laws-/, "");
  const target = join(output, "din-" + capture + "-executable" + extname(receipt.path));
  const pending = target + ".partial";
  await mkdir(output, { recursive: true });
  await copyFile(receipt.path, pending, constants.COPYFILE_EXCL);
  try {
    const hash = createHash("sha256");
    for await (const chunk of createReadStream(pending)) hash.update(chunk);
    if (hash.digest("hex") !== receipt.sha256) throw Error("The preserved DIN executable changed");
    await rename(pending, target);
  } finally {
    await rm(pending, { force: true });
  }
}

/** 🧪️ Runs exact Norm and receiving laws through the mounted compiler provider. */
class MountedNormAcceptanceLaws extends BundleScript {
  async run(segments: string[]): Promise<void> {
    const [name] = segments;
    const selection = name && selections.get(name);
    if (!selection || segments.length !== 1) throw Error(("Select exactly one group: " + [...selections.keys()].join(", ")));
    const { manifest, group } = selection;
    const receipts = await runAdmittedExactCargoLawsV1({
      invocation: this.invocation,
      control: scriptCompilerAdmissionControlV1(this.invocation, "norm:acceptance:" + name, 0),
      policy: configuredExactCargoLawPolicyV1(),
      nativeEnv: name === "din" ? { RUST_MIN_STACK: process.env.RUST_MIN_STACK ?? commandConfiguration.rustMinStack } : undefined,
      cwd: this.repoRoot,
      manifestPath: join(this.repoRoot, manifest),
      cargoArgs: ["--offline", "--locked"],
      groups: [group],
      progress: async ({ stage, package: packageName, law, artifactDir }) => {
        console.error(JSON.stringify({ stage, package: packageName, law, artifactDir }));
        if (name === "din" && stage === "list" && process.env.SEMIO_RUNTIME_DIAGNOSTICS === "1") {
          try { await preserveDinExecutable(artifactDir); }
          catch (error) { console.error("Could not preserve the diagnostic DIN executable", error); }
        }
      },
    });
    const [receipt] = receipts;
    if (receipts.length !== 1 || !receipt || receipt.package !== group.package ||
        JSON.stringify(receipt.laws) !== JSON.stringify(group.laws) || receipt.assertions !== group.laws.length) {
      throw Error("The focused run did not execute every requested law");
    }
    console.log(JSON.stringify({ receipts }));
  }
}

await receiveScriptProcessInvocation(process.env, invocation =>
  runScriptMain(new ScriptRouter(import.meta.dirname).register("test", MountedNormAcceptanceLaws), { invocation })
);
