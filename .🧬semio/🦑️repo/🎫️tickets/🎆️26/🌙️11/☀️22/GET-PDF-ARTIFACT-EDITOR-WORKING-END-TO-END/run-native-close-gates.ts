import { spawn } from "node:child_process";
import { once } from "node:events";
import { createInterface } from "node:readline";

const historyLaws = [
  "the_authoring_replay_copies_bounded_bytes_per_operation",
  "the_authoring_replay_retains_capacity_independently_of_the_history_length",
  "the_undo_of_a_finalize_over_a_long_history_lands_through_the_driver",
] as const;

/** 🧪️ Runs each native lifecycle and history scope through a single compiler owner. */
const scopes = [
  ["Shared framework ownership", "🧰️framework/Cargo.toml",
    ["semio-framework-actor-receipt", "semio-framework-replication-causal", "semio-framework-value-retirement", "semio-framework-job", "semio-framework-job-receiving", "semio-framework-value-control-contract", "semio-framework-value-clone-source", "semio-framework-replication", "semio-framework-replication-retained-diff", "semio-framework-replication-retained"], []],
  ["PDF lifecycle", "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/Cargo.toml",
    ["semio-s-artifact-stdio-pdf-pdf17-media-in-tests", "semio-s-artifact-stdio-pdf-pdf17-registered-edit-tests"], [
      "media_in_of_the_bachelor_thesis_opens_edits_and_saves_incrementally",
      "window_view_actions_settle_through_the_registered_typed_operation_and_leave_the_document",
    ]],
  ["OS lifecycle", "Cargo.toml",
    ["semio-plugin-mounted-owner", "semio-plugin-guest-contract", "semio-plugin-reactor-context", "semio-plugin-tests-03-2", "semio-os-store-replay-operation", "semio-os-store-engine-replay", "semio-os-store-ledger"], []],
  ["Long history", "Cargo.toml", ["semio-plugin-tests-07-2"], historyLaws],
] as const;
let active: ReturnType<typeof spawn> | undefined;
let cancelled = false;
const cancel = (signal: NodeJS.Signals) => { cancelled = true; active?.kill(signal); };
process.on("SIGINT", cancel).on("SIGTERM", cancel);
try {
  for (const [label, manifest, packages, filters] of scopes) {
    if (cancelled) break;
    console.log("Native gate " + label);
    active = spawn("repo", [
      "cargo", "--store=shared", "--configuration=prototype", "--parallelism=1",
      "--", "test", "--locked", "--manifest-path", manifest,
      ...packages.flatMap(name => ["-p", name]), "--no-fail-fast", ...(filters.length ? ["--", ...filters] : []),
    ], { stdio: ["inherit", "pipe", "inherit"] });
    const closed = once(active, "close");
    const passed = new Set<string>();
    for await (const line of createInterface({ input: active.stdout!, crlfDelay: Infinity })) {
      console.log(line);
      const test = /\btest (\S+) \.\.\. ok\s*$/u.exec(line)?.[1];
      if (test) passed.add(test.split("::").at(-1)!);
    }
    const [exit] = await closed;
    const missing = filters.filter(test => !passed.has(test));
    console.log(label + " exited " + exit);
    if (missing.length) console.error("Native laws without a passing result: " + missing.join(", "));
    if (exit !== 0 || missing.length) process.exitCode = 1;
    active = undefined;
  }
  if (cancelled) process.exitCode = 130;
} finally {
  process.off("SIGINT", cancel).off("SIGTERM", cancel);
}
