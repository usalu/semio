export const nativeRunIdV1 = "20261229T112808126Z-45268-wx9a89";
export const nativeRunCommandV1 = "repo test-rust semio_renderer_wgpu_shell_actions::staged_actions__shell_actions::dispatch_action_child::plugins_chat::native_hub_group::tests::native_hub_group_plans_portable_source_bound_cases semio_";

type Receipt = { id: string; pid?: number; startedAtMs?: number; command: string; state: string; exitCode?: number | null };

/** 🧾️ Binds native settlement to the observed managed receipt. */
export function nativeReleaseReceiptStateV1(run: Receipt): "waiting" | "settled" | "invalid" {
  if (run.id !== nativeRunIdV1 || run.pid !== 45268 || run.startedAtMs !== 1798543688126 || run.command !== nativeRunCommandV1) return "invalid";
  if (run.state === "running" && run.exitCode == null) return "waiting";
  if (run.state === "finished" && run.exitCode === 0 || run.state === "failed" && Number.isInteger(run.exitCode) && run.exitCode !== 0) return "settled";
  return "invalid";
}

/** 🧷️ Identifies only an explicit canonical registry generation run. */
export function registryProducerCommandV1(command: string): boolean {
  return command === "repo run @semio-tech/s-dev-composition:generate" || command === "repo run @semio-tech/s-dev-composition:generate --language=en";
}

/** 🪪️ Validates an explicitly selected registry producer and its settlement. */
export function registryProducerStateV1(id: string, run: Receipt): "waiting" | "settled" | "invalid" {
  if (!/^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u.test(id) || run.id !== id || run.pid !== Number(id.split("-")[1]) || !registryProducerCommandV1(run.command)) return "invalid";
  if (run.state === "running" && run.exitCode == null) return "waiting";
  if (run.state === "finished" && run.exitCode === 0 || run.state === "failed" && Number.isInteger(run.exitCode) && run.exitCode !== 0) return "settled";
  return "invalid";
}
