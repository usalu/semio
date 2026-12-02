/** 🌐️ Starts the retained WGPU Chromium journey when the canonical route serves its page. */
import { join } from "node:path";
import { deadlineMs, runId, runWatchedProbe } from "./🔍️watch-evidence.mjs";

const id = runId(process.env.SEMIO_PROBE_RUN_ID);
const deadline = Date.now() + deadlineMs(process.env.SEMIO_PROBE_DEADLINE);

const url = "http://127.0.0.1:6118/?plugin=generation3d";
async function serves() {
  try {
    const response = await fetch(url, { signal: AbortSignal.timeout(2000) });
    const html = response.headers.get("content-type")?.includes("text/html");
    await response.body?.cancel();
    return response.ok && html;
  } catch {
    return false;
  }
}
while (!await serves()) {
  if (Date.now() >= deadline) throw Error("Canonical route did not become ready before the deadline");
  await Bun.sleep(Math.min(5000, Math.max(1, deadline - Date.now())));
}
console.log("[DEBUG] Canonical WGPU HTTP route is accepting requests");
const wire = await runWatchedProbe(deadline, [join(import.meta.dir, "wgpu-component-wire-proof.mjs"), "--activated=wgpu", new URL(url).origin]);
if (wire !== 0) throw Error("Canonical WGPU component wire verification failed");
process.exitCode = await runWatchedProbe(deadline, [join(import.meta.dir, "🐍️wgpu-journey-probe.mjs")], {
  SEMIO_PROBE_URL: url,
  SEMIO_PROBE_OUT: "wgpu-journey/canonical-" + id,
  SEMIO_PROBE_BOOT: "300",
  SEMIO_PROBE_ONLY: "",
});
