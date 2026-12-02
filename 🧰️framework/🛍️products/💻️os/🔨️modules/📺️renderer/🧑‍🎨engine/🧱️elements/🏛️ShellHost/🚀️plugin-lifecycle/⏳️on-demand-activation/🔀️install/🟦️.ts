import type { PluginInstallOutcome } from "../../../../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx";

/** 🔀️ Waits for another owner to settle before retrying an install; only the returned outcome is authoritative. */
export async function awaitDemandInstallV1(install: () => Promise<PluginInstallOutcome>, wait: (signal: AbortSignal) => Promise<void>, signal: AbortSignal): Promise<Exclude<PluginInstallOutcome, "in-flight">> {
  for (;;) {
    signal.throwIfAborted();
    const outcome = await install();
    signal.throwIfAborted();
    if (outcome !== "in-flight") return outcome;
    await wait(signal);
  }
}

