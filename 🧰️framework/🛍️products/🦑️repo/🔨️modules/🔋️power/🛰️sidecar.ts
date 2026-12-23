import { join } from "node:path";
import { homedir } from "node:os";
import { fileURLToPath } from "node:url";
import { setTimeout as delay } from "node:timers/promises";
import { readFile, rename, writeFile } from "node:fs/promises";
import { ownProcessIdentityV1 } from "../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import * as protocol from "../🤝️shared-worktree/🔁️replica/🧷️sidecars/🟦️.ts";
import { inventory, monitor } from "./🟦️.ts";
import { calibration } from "./📈️calibration/🟦️.ts";
import { restartVerified } from "./🥾️restart/🟦️.ts";
import { jobsIdle } from "./🎟️jobs/🟦️.ts";

const {
  SEMIO_FLEET_STORE_ROOT: store,
  SEMIO_FLEET_ORIGIN: self,
  SEMIO_FLEET_ROOT: worktree,
  SEMIO_FLEET_SIDECAR_RECORD: record,
  SEMIO_FLEET_SIDECAR_LEASE: base,
  SEMIO_FLEET_SIDECAR_LEASE_MS: declared,
} = process.env;
if (!store || !self || !worktree || !record || !base || !/^g[0-9]+-(server|m[0-9]+)$/.test(self)) throw Error("fleet context missing");
const abort = new AbortController(),
  stop = () => abort.abort();
for (const name of ["SIGTERM", "SIGINT"] as const) process.once(name, stop);
const startedMs = Date.now(),
  entrySha256 = protocol.sidecarEntryHashV1(fileURLToPath(import.meta.url));
if (!entrySha256) throw Error("power entry unreadable");
const lease = protocol.sidecarLeaseOfV1(base, process.pid),
  expire = Number(declared) || protocol.sidecarProtocolV1.leaseMilliseconds;
const tick = () => {
  const other = protocol.readSidecarRecordV1(record);
  if (other && other.pid !== process.pid && protocol.sidecarRecordLivesV1(other) && Date.now() - other.wallMs < 15000) return stop();
  if (protocol.sidecarLeaseExpiredV1(lease, Date.now(), expire, startedMs)) return stop();
  protocol.writeSidecarRecordV1(record, {
    version: 1,
    name: "fleet-power",
    ...ownProcessIdentityV1(),
    startedMs,
    wallMs: Date.now(),
    entrySha256,
  });
};
tick();
const heartbeat = setInterval(tick, 2000);
const root = join(store, "v1", "fleet", "power"),
  observe = monitor(store, self, join(homedir(), ".config", "semio", "power.json"));
let restart = false,
  checked = 0,
  assessed = 0;
try {
  while (!abort.signal.aborted) {
    const at = Date.now(),
      signal = AbortSignal.any([abort.signal, AbortSignal.timeout(14000)]);
    let next = at + 15000;
    try {
      const config = inventory(JSON.parse(await readFile(join(root, "inventory.json"), { encoding: "utf8", signal })));
      if (!config.observers.every((o) => o.split("-")[0] === self.split("-")[0])) throw Error("wrong group");
      const index = config.observers.indexOf(self);
      if (index >= 0) {
        const offset = Math.floor((index * 15000) / config.observers.length);
        next = (Math.floor((at - offset) / 15000) + 1) * 15000 + offset;
        if (next - at < 7500) next += 15000;
      }
      if (at - checked >= 300000) {
        restart = await restartVerified(signal);
        checked = at;
      }
      const idle = await jobsIdle(worktree, signal);
      const path = join(root, self + ".heartbeat"),
        temporary = path + "." + process.pid;
      signal.throwIfAborted();
      await writeFile(temporary, JSON.stringify({ self, at, restart, idle }), { mode: 0o600 });
      await rename(temporary, path);
      if ((await observe(signal)) && at - assessed >= 900000) {
        assessed = at;
        const report = await calibration(store, self, at);
        signal.throwIfAborted();
        await writeFile(temporary, JSON.stringify(report), { mode: 0o600 });
        await rename(temporary, join(root, self + ".calibration"));
      }
    } catch (error) {
      if ((error as NodeJS.ErrnoException).code !== "ENOENT" && !abort.signal.aborted)
        console.error("Power observation failed / Strommessung fehlgeschlagen", at);
    }
    await delay(Math.max(1000, next - Date.now()), undefined, { signal: abort.signal }).catch(() => {});
  }
} finally {
  clearInterval(heartbeat);
}
