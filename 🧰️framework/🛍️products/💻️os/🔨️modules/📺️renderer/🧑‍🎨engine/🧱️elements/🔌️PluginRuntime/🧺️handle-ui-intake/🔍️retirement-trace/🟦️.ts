/** 🔍️ Records bounded opt-in lifecycle turn starts without changing their scheduling or failure. */
export function markInstanceLifecycleTurnV1(pluginId: string, instanceId: number, step: number, phase: "captured-ack" | "begin-close" | "accepted-ack" | "owner-close" | "retired-ack" | "close" | "poll" | "dispose"): void {
  try {
    if (globalThis.localStorage?.getItem("SEMIO_RUNTIME_DIAGNOSTICS") !== "1" && globalThis.localStorage?.getItem("SEMIO_RUNTIME_DIAGNOSTICS_INSTANCE_RETIREMENT") !== "1") return;
    const name = "semio.instance.lifecycle.turn";
    if (performance.getEntriesByName(name, "mark").length >= 128) performance.clearMarks(name);
    performance.mark(name, { detail: { pluginId, instanceId, step, phase } });
  } catch {}
}

/** 🔍️ Records a bounded opt-in completion mark without affecting retirement. */
export function markRetirementV1(name: string, pluginId: string, instanceId: number): void {
  try {
    if (globalThis.localStorage?.getItem("SEMIO_RUNTIME_DIAGNOSTICS") !== "1" && globalThis.localStorage?.getItem("SEMIO_RUNTIME_DIAGNOSTICS_INSTANCE_RETIREMENT") !== "1") return;
    if (performance.getEntriesByName(name, "mark").length >= 128) performance.clearMarks(name);
    performance.mark(name, { detail: { pluginId, instanceId } });
  } catch {}
}
