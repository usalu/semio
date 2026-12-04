/** 🕸️ Starts the ticket's Chromium journey when the canonical Generation3d React route accepts connections. */
import { join } from "node:path";
import { mkdirSync, writeFileSync, renameSync } from "node:fs";
import { deadlineMs, runId } from "./🔍️watch-evidence.mjs";
import { canonicalReactInput, canonicalReactLease, canonicalReactOrigin } from "./🔍️canonical-react-lease.mjs";

const id = runId(process.env.SEMIO_PROBE_RUN_ID);
const input = canonicalReactInput(process.env);
const started = Date.now();
const deadline = started + deadlineMs(process.env.SEMIO_PROBE_DEADLINE);
const evidence = join(import.meta.dir, "🗑️generated");
mkdirSync(evidence, { recursive: true });
const marker = join(evidence, `canonical-react-${id}.started.json`);
writeFileSync(marker, JSON.stringify({ id, started, deadline, input }), { flag: "wx" });

async function serves(url: string) {
  try {
    const response = await fetch(url, { signal: AbortSignal.timeout(2000) });
    const html = response.headers.get("content-type")?.includes("text/html");
    await response.body?.cancel();
    return response.ok && html;
  } catch {
    return false;
  }
}
let selected: ReturnType<typeof canonicalReactLease>;
let lastError: unknown;
let url = "";
while (true) {
  try {
    selected = canonicalReactLease(process.cwd(), input);
    if (selected) {
      url = canonicalReactOrigin(selected.lease) + "/?plugin=generation3d";
      if (await serves(url)) break;
    }
  } catch (error) { lastError = error; }
  if (Date.now() >= deadline) throw Error(`Canonical owner route did not become ready: ${String(lastError ?? "no serving lease")}`);
  await Bun.sleep(Math.min(5000, Math.max(1, deadline - Date.now())));
}
const staged = `${marker}.stage`;
writeFileSync(staged, JSON.stringify({ id, started, deadline, input, selected }), { flag: "wx" });
renameSync(staged, marker);
console.log("[DEBUG] Canonical React HTTP route is accepting requests");
const child = Bun.spawn([
  "repo", "tools", "exec", "--light", "bun", "--", join(import.meta.dir, "🔍️browser-probe.ts"),
  "--url=" + url, "--mode=interact", "--steps=example,hover,select,orbit", "--example=box-shell-preview",
  "--settle=180", "--label=canonical-react-" + id,
], { stdout: "inherit", stderr: "inherit" });
process.on("SIGINT", () => child.kill("SIGINT"));
let expired = false;
const timer = setTimeout(() => { expired = true; child.kill("SIGTERM"); setTimeout(() => child.kill("SIGKILL"), 5000).unref(); }, Math.max(1, deadline - Date.now()));
const code = await child.exited;
clearTimeout(timer);
if (!canonicalReactLease(process.cwd(), input, selected)) throw Error("Canonical React lease vanished during the first probe");
if (!expired && code === 0) { writeFileSync(staged, JSON.stringify({ id, started, deadline, input, selected, firstComplete: true }), { flag: "wx" }); renameSync(staged, marker); }
process.exitCode = expired ? 1 : code;
