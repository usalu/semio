/** 🧪️ Queues exact Architect native regressions after the active native build releases its compiler resources. */
import assert from "node:assert/strict";
import { dirname, resolve } from "node:path";
import { setTimeout } from "node:timers/promises";
import { fileURLToPath } from "node:url";

const workspace = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../../../..");
const previous = process.argv[2];
assert.match(previous ?? "", /^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/);
const environment: NodeJS.ProcessEnv = { ...process.env };
delete environment.SEMIO_HOST_CAPACITY;
delete environment.SEMIO_RUN_ID;
delete environment.SEMIO_RUN_DIRECTORY;
const controller = new AbortController();
process.once("SIGINT", () => controller.abort());
process.once("SIGTERM", () => controller.abort());

const catalog = "semio_s_artifact_architect_program_catalog::standards::v1::subsets::any::schema";
const panels = "semio_s_artifact_architect_program_panels::mirror::standards::v1::subsets::any::io::component::tests";
const manifest = "semio_s_artifact_architect_program_inferences::standards::v1::subsets::any::schema::inferences::component::check_results::tests";
const tests = [
  `${catalog}::diff::tests::cold_projection_retains_unmodified_allocations_and_rejects_atomically`,
  `${panels}::adjacency_import_moves_by_identity_and_keeps_rejected_rows_intact`,
  ...[
    "validation_entity_rows_preserve_first_owner_and_localized_duplicates",
    "requirement_cursor_matches_fixture_and_validator_in_both_locales",
    "element_reference_cursor_matches_validator_and_fixture",
    "following_cursor_uses_element_membership_and_matches_validator",
    "terminal_conflict_cursor_matches_validator_and_fixture",
  ].map(test => `${catalog}::inferences::tests_validate::${test}`),
  ...[
    "conflict_pages_match_independent_fixture_and_full_order",
    "grouped_conflict_count_matches_fixture_and_full_traversal",
    "captured_conflicts_group_and_page_like_checks_panel",
    "check_render_v1_matches_global_grouped_and_validation_vectors",
  ].map(test => `${catalog}::inferences::tests_adjacency::${test}`),
  ...[
    "native_manifest_admission_matches_neutral_contract",
    "staged_admission_matches_every_neutral_case_at_one_step_frontiers",
    "staged_admission_cancels_and_retires_at_every_frontier",
    "staged_limits_match_neutral_policy_vectors",
  ].map(test => `${manifest}::${test}`),
];

async function previousRun() {
  const child = Bun.spawn(["repo", "run-record", "show", previous!, "--json"], {
    cwd: workspace, env: environment, stdout: "pipe", stderr: "inherit", signal: controller.signal,
  });
  const result = await new Response(child.stdout).json() as { state: string; command: string; exitCode?: number };
  assert.equal(await child.exited, 0, "Previous native test receipt could not be read");
  assert.match(result.command, /\btest-rust\b/);
  return result;
}

let result = await previousRun();
if (result.state === "running") console.log(`Waiting for native test receipt ${previous}`);
while (result.state === "running") {
  await setTimeout(30_000, undefined, { signal: controller.signal });
  result = await previousRun();
}
assert.equal(result.exitCode, 0, "The active native test batch needs recovery before the follow-up batch");
const child = Bun.spawn(["repo", "--tool=semio", "test-rust", "--language=en", "--", ...tests], {
  cwd: workspace, env: environment, stdout: "inherit", stderr: "inherit", signal: controller.signal,
});
process.exitCode = await child.exited;
