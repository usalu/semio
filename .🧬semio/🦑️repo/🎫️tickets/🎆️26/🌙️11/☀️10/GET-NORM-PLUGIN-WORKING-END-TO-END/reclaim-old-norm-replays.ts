#!/usr/bin/env repo
import { readdirSync, readFileSync, rmSync, statSync } from "node:fs";
import { join } from "node:path";
import { claimServeInstanceV1, parseServeInstanceLeaseV1, readServeInstanceLeaseV1, releaseServeInstanceV1, serveInstanceLayoutV1, SERVE_INSTANCE_POLICY_V1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🪪️instance/🟦️.ts";
import { root } from "./guarded-play.ts";

const apply = process.argv.includes("--apply");
const profile = process.argv.includes("--release") ? "release" : "prototype", variant = "standards";
const directory = join(root, ".cache/b/p/m/browser", profile, SERVE_INSTANCE_POLICY_V1.directory);
const cutoff = Date.now() - 2 * 24 * 60 * 60 * 1000;

/** 🧍️ Treats any PID that cannot be checked as potentially live. */
function alive(pid: number): boolean {
  try { process.kill(pid, 0); return true; }
  catch (error) { return (error as NodeJS.ErrnoException).code !== "ESRCH"; }
}

for (const ownerKey of readdirSync(directory)) {
  if (!/^[a-f0-9]{16}$/u.test(ownerKey)) continue;
  const instance = join(directory, ownerKey, variant);
  const leasePath = join(instance, SERVE_INSTANCE_POLICY_V1.lease);
  let lease;
  try { lease = parseServeInstanceLeaseV1(JSON.parse(readFileSync(leasePath, "utf8"))); }
  catch { continue; }
  if (!lease.owner.startsWith("norm-replay-") || lease.variant !== variant || lease.profile !== profile ||
      lease.startedAtMs >= cutoff || alive(lease.pid)) continue;
  const layout = serveInstanceLayoutV1(root, lease.owner, variant, profile);
  if (layout.root !== instance || statSync(instance).mtimeMs >= cutoff) continue;
  if (!apply) { console.log(`Dormant ${profile} replay ${ownerKey}`); continue; }
  const latest = readServeInstanceLeaseV1(layout);
  if (latest?.pid !== lease.pid || latest.owner !== lease.owner ||
      claimServeInstanceV1(layout, { ...lease, pid: process.pid, state: "starting", startedAtMs: Date.now() }).role !== "holder") continue;
  try {
    for (const generated of [layout.modules, layout.activation, layout.extensions, join(layout.root, "🔖️")]) {
      rmSync(generated, { recursive: true, force: true });
    }
    console.log(`Reclaimed the generated files of ${profile} replay ${ownerKey}`);
  } finally { releaseServeInstanceV1(layout, process.pid); }
}
