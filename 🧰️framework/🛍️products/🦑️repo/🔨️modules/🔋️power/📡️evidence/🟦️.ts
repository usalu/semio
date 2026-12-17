import { lstat, readFile } from "node:fs/promises";
import { createConnection } from "node:net";
import { join } from "node:path";
import { readSeriesV1 } from "../../../../../🔨️modules/🏃️process/🏗️build/📈️metrics/🟦️.ts";
import type { MetricsPointV1 } from "../../../../../🔨️modules/🏃️process/🏗️build/📈️metrics/🟦️.ts";
import { requireFleetAddressSetV1 } from "../../🤝️shared-worktree/🗺️topology/🧭️addresses/🟦️.ts";
import meshSchema from "../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🧬️schema/🔣️.json" with { type: "json" };

export type Evidence = { offline: boolean; idle: boolean; maintenance: boolean; healthy: boolean; at: number };

type Probe = "reachable" | "absent" | "unknown";

type EvidencePorts = {
  read(path: string, signal: AbortSignal): Promise<unknown>;
  marker(path: string): Promise<boolean>;
  metrics(directory: string, fromMs: number, toMs: number): Readonly<Record<string, readonly MetricsPointV1[]>>;
  probe(address: string, port: number, signal: AbortSignal): Promise<Probe>;
};

const absenceMs = 120_000;
const evidenceLifetimeMs = 1_800_000;
const idleProximityMs = 60_000;
const unknown: Evidence = { offline: false, idle: false, maintenance: true, healthy: false, at: 0 };
const requiredGauges = ["build.tasks.running", "build.tasks.queued"];
const optionalGauges = ["exec.queue.running", "exec.queue.queued", "pool.running", "pool.held"];
const absenceErrors = new Set(["ECONNREFUSED", "ETIMEDOUT", "EHOSTDOWN"]);

const record = (value: unknown): Record<string, unknown> => {
  if (typeof value !== "object" || value === null || Array.isArray(value)) throw Error("Invalid fleet evidence record");
  return value as Record<string, unknown>;
};

const timestamp = (value: unknown, now: number): number => {
  if (typeof value !== "number" || !Number.isSafeInteger(value) || value <= 0 || value > now) throw Error("Invalid fleet evidence time");
  return value;
};

const identity = (value: Record<string, unknown>, id: unknown, target: string): void => {
  if (value.version !== 1 || id !== target) throw Error("Invalid fleet evidence identity");
};

const fileMissing = (error: unknown): boolean => (error as { code?: string } | null)?.code === "ENOENT";

const readOptional = async (ports: EvidencePorts, path: string, signal: AbortSignal): Promise<Record<string, unknown> | null> => {
  try {
    return record(await ports.read(path, signal));
  } catch (error) {
    if (fileMissing(error)) return null;
    throw error;
  }
};

const isUpdating = (ready: Record<string, unknown> | null, upgrade: Record<string, unknown> | null, target: string, now: number): boolean => {
  if (ready !== null) {
    identity(ready, ready.origin, target);
    const updatedMs = timestamp(ready.updatedMs, now);
    if (typeof ready.state !== "string" || typeof ready.ready !== "boolean") throw Error("Invalid fleet setup evidence");
    if (now - updatedMs <= evidenceLifetimeMs && (ready.refreshing === true || (!ready.ready && ["starting", "running", "retrying", "waiting", "backoff"].includes(ready.state)))) return true;
  }
  if (upgrade === null) return false;
  identity(upgrade, upgrade.originId, target);
  const updatedMs = timestamp(upgrade.atMs, now);
  if (typeof upgrade.state !== "string") throw Error("Invalid fleet upgrade evidence");
  return now - updatedMs <= evidenceLifetimeMs && ["recovering", "waiting"].includes(upgrade.state);
};

const readIdle = (ports: EvidencePorts, directory: string, at: number, now: number): boolean => {
  const cutoff = at - idleProximityMs;
  const metrics = ports.metrics(join(directory, "metrics"), Math.max(0, cutoff), now);
  const points = (id: string) => (metrics[id] ?? []).filter(([start, width]) => start + width >= cutoff && start <= now);
  const zero = ([, , , count, min, max, sum, last]: MetricsPointV1) => count > 0 && min === 0 && max === 0 && sum === 0 && last === 0;
  return requiredGauges.every(id => {
    const readings = points(id);
    return readings.some(([start]) => start >= cutoff && start <= at + idleProximityMs) && readings.every(zero);
  }) && optionalGauges.every(id => points(id).every(zero));
};

/** 🧭️ Binds local evidence and network probes to the recovery reader. */
export function createEvidenceReader(ports: EvidencePorts) {
  return async (storeRoot: string, target: string, now: number, signal: AbortSignal): Promise<Evidence> => {
    if (signal.aborted || !Number.isSafeInteger(now) || now <= 0 || !/^[a-z][a-z0-9-]{0,63}$/u.test(target)) return { ...unknown };

    const v1 = join(storeRoot, "v1");
    const directory = join(v1, "origins", target);
    try {
      const [activity, attest, pool, enrolledAddresses, marker, retirement, ready, upgrade] = await Promise.all([
        ports.read(join(directory, "activity.json"), signal).then(record),
        ports.read(join(directory, "attest.json"), signal).then(record),
        ports.read(join(directory, "pool.json"), signal).then(record),
        ports.read(join(directory, "addresses.json"), signal).then(requireFleetAddressSetV1),
        ports.marker(join(v1, "fleet", "power", "maintenance", target)),
        readOptional(ports, join(directory, "retired.json"), signal),
        readOptional(ports, join(directory, "ready.json"), signal),
        readOptional(ports, join(directory, "newer-code.json"), signal),
      ]);
      if (signal.aborted) return { ...unknown };
      identity(activity, activity.originId, target);
      identity(attest, attest.originId, target);
      identity(pool, pool.origin, target);
      identity(enrolledAddresses, enrolledAddresses.origin, target);
      if (retirement !== null) {
        identity(retirement, retirement.originId, target);
        if (typeof retirement.retired !== "boolean") throw Error("Invalid fleet retirement evidence");
      }

      const activityAt = timestamp(activity.wallMs, now);
      const at = Math.max(activityAt, timestamp(attest.wallMs, now));
      const poolAt = timestamp(pool.updatedMs, now);
      const addressAt = timestamp(enrolledAddresses.observedAtMs, now);
      const maintenance = marker || retirement?.retired === true || isUpdating(ready, upgrade, target, now);
      const age = now - at;
      if (age > evidenceLifetimeMs || now - addressAt > evidenceLifetimeMs) return { ...unknown, at, maintenance };

      const addresses = [...new Set(enrolledAddresses.addresses.filter(row => row.scope !== "global").map(row => row.address))];
      if (addresses.length === 0) return { ...unknown, at, maintenance };

      const probes = await Promise.all(addresses.flatMap(address =>
        [meshSchema.definitions.Policy.const.port, 22].map(port => ports.probe(address, port, signal))
      ));
      if (signal.aborted) return { ...unknown };
      const healthy = age <= absenceMs && probes.includes("reachable");
      const offline = age > absenceMs && probes.every(result => result === "absent");
      const idle = offline && !maintenance && activity.stage === "pause" && at - activityAt <= idleProximityMs
        && Math.abs(at - poolAt) <= idleProximityMs && pool.running === 0 && pool.held === 0
        && readIdle(ports, directory, at, now);
      return { offline, idle, maintenance, healthy, at };
    } catch {
      return { ...unknown };
    }
  };
}

const ports: EvidencePorts = {
  async read(path, signal) {
    return JSON.parse(await readFile(path, { encoding: "utf8", signal }));
  },
  async marker(path) {
    try {
      await lstat(path);
      return true;
    } catch (error) {
      if (fileMissing(error)) return false;
      throw error;
    }
  },
  metrics(directory, fromMs, toMs) {
    return readSeriesV1({ directory, fromMs, toMs }).metrics;
  },
  probe(address, port, signal) {
    if (signal.aborted) return Promise.resolve("unknown");
    return new Promise(resolve => {
      const socket = createConnection({ host: address, port, signal: AbortSignal.any([signal]), timeout: 1_500 });
      const finish = (result: Probe) => {
        socket.destroy();
        resolve(result);
      };
      socket.once("connect", () => finish("reachable"));
      socket.once("timeout", () => finish("absent"));
      socket.once("error", (error: NodeJS.ErrnoException) => finish(absenceErrors.has(error.code ?? "") ? "absent" : "unknown"));
    });
  },
};

/** 📡️ Reads the last fleet heartbeat, observed idle state, maintenance state and current private reachability. */
export const evidence = createEvidenceReader(ports);
