import { open, readFile, rename, writeFile, stat, lstat, appendFile } from "node:fs/promises";
import { join } from "node:path";
import { createHash, createHmac, randomUUID } from "node:crypto";
import { compileJsonSchemaSubset } from "../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import authSchema from "./🧬️authority.json" with { type: "json" };
import schema from "./🧬️inventory.json" with { type: "json" };
import { readDevice, cyclePlug, type Plug } from "./🔌️shelly/🟦️.ts";
import { decide, type Sample } from "./🛡️policy/🟦️.ts";
import { evidence } from "./📡️evidence/🟦️.ts";

type Outlet = Omit<Plug, "password" | "name"> & { name: string | null };
type Inventory = { observers: string[]; outlets: Outlet[] };
type Vote = { observer: string; at: number; incident: string; allow: boolean };
type Binding = Outlet & { target: string; maxWatts: number; restartVerified: boolean };
type Authority = { passwords: Record<string, string>; bindings: Binding[] };
const authCheck = compileJsonSchemaSubset(authSchema, authSchema);
const check = compileJsonSchemaSubset(schema, schema);
const key = (o: Outlet) => o.id + "." + o.channel;
const missing = (e: unknown) => (e as NodeJS.ErrnoException).code === "ENOENT";
async function read(path: string) {
  try {
    return JSON.parse(await readFile(path, "utf8"));
  } catch (e) {
    if (!missing(e)) throw e;
  }
}
async function markerExists(path: string) {
  try {
    await lstat(path);
    return true;
  } catch (error) {
    if (missing(error)) return false;
    throw error;
  }
}
async function paused(root: string, target: string) {
  return (await markerExists(join(root, "paused"))) || (await markerExists(join(root, "maintenance", target)));
}
async function publish(path: string, data: unknown) {
  const temporary = path + "." + randomUUID() + ".tmp";
  await writeFile(temporary, JSON.stringify(data), { flag: "wx", mode: 0o600 });
  await rename(temporary, path);
}

export function inventory(value: unknown): Inventory {
  if (check.validate(value).length) throw Error("invalid power inventory");
  const { outlets, observers } = value as Inventory;
  if (
    new Set(observers).size !== observers.length ||
    new Set(outlets.map(key)).size !== outlets.length ||
    outlets.some((a) => outlets.some((b) => (a.host === b.host) !== (a.id === b.id)))
  )
    throw Error("ambiguous device");
  return { outlets, observers };
}

export function quorum(observers: string[], votes: Vote[], incident: string, now: number) {
  const fresh = votes.filter((v) => observers.includes(v.observer) && Number.isSafeInteger(v.at) && now >= v.at && now - v.at <= 45000);
  return (
    fresh.every((v) => v.incident === incident && v.allow === true) && new Set(fresh.map((v) => v.observer)).size > observers.length / 2
  );
}

export async function claim(root: string, target: string, event: object) {
  const path = join(root, target + ".attempt");
  try {
    const file = await open(path, "wx", 0o600);
    try {
      await file.writeFile(JSON.stringify(event));
      await file.sync();
    } finally {
      await file.close();
    }
    return true;
  } catch (e) {
    if ((e as NodeJS.ErrnoException).code === "EEXIST") return false;
    throw e;
  }
}

export async function authority(path: string, config: Inventory, self: string): Promise<Authority> {
  let file;
  try {
    file = await lstat(path);
  } catch (e) {
    if (missing(e)) return { passwords: {}, bindings: [] };
    throw e;
  }
  if (
    !file.isFile() ||
    file.size > 131072 ||
    (process.platform !== "win32" && ((file.mode & 0o077) !== 0 || file.uid !== process.getuid?.()))
  )
    throw Error("insecure power authority");
  const auth: Authority = await read(path);
  if (authCheck.validate(auth).length) throw Error("invalid power authority");
  const targets = new Set<string>(),
    keys = new Set<string>();
  for (const b of auth.bindings) {
    if (
      !/^g[0-9]+-m[0-9]+$/.test(b.target) ||
      b.target.split("-")[0] !== self.split("-")[0] ||
      targets.has(b.target) ||
      keys.has(key(b)) ||
      !b.name ||
      b.restartVerified !== true ||
      !Number.isFinite(b.maxWatts) ||
      b.maxWatts <= 0 ||
      !auth.passwords[b.id] ||
      config.outlets.filter((o) => o.name === b.name).length !== 1 ||
      !config.outlets.some((o) => key(o) === key(b) && o.name === b.name && o.host === b.host)
    )
      throw Error("invalid power binding");
    targets.add(b.target);
    keys.add(key(b));
  }
  return auth;
}

async function servicesReady(store: string, target: string, now: number, attempt: number) {
  const snapshot = await read(join(store, "v1", "origins", target, "sidecars.json"));
  if (
    snapshot?.originId !== target ||
    snapshot.gate?.healthy !== true ||
    snapshot.gate.store !== "ok" ||
    !Number.isSafeInteger(snapshot.wallMs) ||
    snapshot.wallMs <= attempt ||
    snapshot.wallMs > now ||
    now - snapshot.wallMs > 45000
  )
    return false;
  return ["build-agent", "fleet-mesh"].every((name) =>
    snapshot.roles.some(
      (role: Record<string, unknown>) =>
        role.name === name &&
        role.state === "running" &&
        typeof role.recordAgeMs === "number" &&
        role.recordAgeMs >= 0 &&
        role.recordAgeMs <= 15000 &&
        typeof role.startedMs === "number" &&
        role.startedMs > attempt &&
        role.startedMs <= now,
    ),
  );
}

export function monitor(
  storeRoot: string,
  self: string,
  authorityPath: string,
  ports = { readDevice, cyclePlug, evidence, now: Date.now },
) {
  const root = join(storeRoot, "v1", "fleet", "power"),
    history = new Map<string, Sample[]>(),
    healthySince = new Map<string, { start: number; last: number }>();
  const emit = async (event: object) => {
    const path = join(root, self + ".jsonl");
    if (((await stat(path).catch(() => null))?.size ?? 0) > 8_000_000) await rename(path, path + ".1");
    await appendFile(path, JSON.stringify(event) + "\n", { mode: 0o600 });
  };
  return async (signal: AbortSignal) => {
    const raw = await read(join(root, "inventory.json"));
    if (!raw || !/^g[0-9]+-(server|m[0-9]+)$/.test(self)) return;
    const config = inventory(raw);
    if (!config.observers.includes(self)) return;
    const auth = await authority(authorityPath, config, self);
    for (const [id, samples] of history) if ((samples.at(-1)?.at ?? 0) < ports.now() - 45000) history.delete(id);
    const snapshots: Record<string, object> = {};
    const devices = [...new Set(config.outlets.map((o) => o.id))];
    await Promise.all(
      devices.map(async (id) => {
        const outlets = config.outlets.filter((o) => o.id === id);
        const plugs: Plug[] = outlets.map((o) => ({ ...o, name: o.name ?? undefined, password: auth.passwords[id] ?? "" }));
        const readings = await ports.readDevice(plugs, signal).catch(() => undefined);
        const at = ports.now();
        for (const [index, o] of outlets.entries()) {
          const plug = plugs[index]!;
          const b = auth.bindings.find((b) => key(b) === key(o) && b.target !== self);
          try {
            signal.throwIfAborted();
            const reading = readings?.get(o.channel);
            if (!reading) throw Error("missing reading");
            const row = { ...reading, at, target: b?.target };
            snapshots[key(o)] = row;
            if (!b) continue;
            const state = await ports.evidence(storeRoot, b.target, ports.now(), signal);
            const incident = createHash("sha256")
              .update(JSON.stringify([b.target, key(o), o.name, b.maxWatts, state.at, config.observers]))
              .digest("hex");
            const confirmed = async () => {
              const beat = await read(join(root, b.target + ".heartbeat"));
              return (
                beat?.self === b.target &&
                beat.restart === true &&
                beat.idle === true &&
                Number.isSafeInteger(beat.at) &&
                Math.abs(beat.at - state.at) <= 45000 &&
                ports.now() - beat.at > 120000
              );
            };
            const allow =
              !(await paused(root, b.target)) &&
              (await confirmed()) &&
              state.offline &&
              state.idle &&
              !state.maintenance &&
              reading.safe &&
              reading.on &&
              reading.watts <= b.maxWatts;
            const votePath = (who: string) => join(root, b.target + "." + who + ".vote");
            const sign = (v: Vote) =>
              createHmac("sha256", plug.password)
                .update(JSON.stringify([v.observer, v.at, v.incident, v.allow]))
                .digest("hex");
            const local = { observer: self, at: row.at, incident, allow };
            await publish(votePath(self), { ...local, signature: sign(local) });
            const majority = async () => {
              const votes: Vote[] = [];
              for (const who of config.observers) {
                const vote = await read(votePath(who));
                if (vote?.observer === who && who !== b.target && vote.signature === sign(vote)) votes.push(vote);
              }
              return quorum(config.observers, votes, incident, ports.now());
            };
            const sample: Sample = {
              ...row,
              offline: state.offline,
              idle: state.idle,
              maintenance: state.maintenance,
              quorum: await majority(),
            };
            const samples = (history.get(incident) ?? []).filter((s) => row.at - s.at < 600000);
            if (allow) {
              samples.push(sample);
              history.set(incident, samples);
            } else {
              history.delete(incident);
              samples.length = 0;
            }
            const path = join(root, "fleet.attempt"),
              attempt = await read(path);
            const healthy =
              attempt?.target === b.target &&
              state.healthy &&
              reading.on &&
              reading.safe &&
              !state.maintenance &&
              (await servicesReady(storeRoot, b.target, row.at, attempt.at));
            const prior = healthySince.get(b.target);
            if (!healthy) healthySince.delete(b.target);
            else if (!prior || row.at <= prior.last || row.at - prior.last > 45000)
              healthySince.set(b.target, { start: row.at, last: row.at });
            else prior.last = row.at;
            Object.assign(row, { state, quorum: sample.quorum, attempt: attempt?.at });
            if (attempt !== undefined) {
              if (attempt?.target !== b.target || attempt.outlet !== key(o)) continue;
              const streak = healthySince.get(b.target);
              const age = row.at - attempt.at;
              const status =
                !reading.on && age > 60000
                  ? "restore-failed"
                  : age > 900000 && !healthy
                    ? "needs-console"
                    : healthy
                      ? "verifying"
                      : "restarting";
              Object.assign(row, { status });
              if (
                attempt.observer === self &&
                Number.isSafeInteger(attempt.at) &&
                state.at > attempt.at &&
                healthy &&
                streak &&
                streak.start > attempt.at &&
                row.at - streak.start >= 600000
              ) {
                await rename(path, join(root, b.target + "." + attempt.at + ".recovered"));
                await emit({ event: "recovered", target: b.target, at: row.at });
              }
              continue;
            }
            if (decide(samples, ports.now(), b.maxWatts, null) !== "cycle") continue;
            const event = { target: b.target, observer: self, at: ports.now(), incident, outlet: key(o) };
            await ports.cyclePlug(plug, b.maxWatts, signal, async () => {
              const final = await ports.evidence(storeRoot, b.target, ports.now(), signal);
              if (
                (await paused(root, b.target)) ||
                !(await confirmed()) ||
                !final.offline ||
                !final.idle ||
                final.maintenance ||
                final.at !== state.at ||
                !(await majority()) ||
                JSON.stringify(await authority(authorityPath, config, self)) !== JSON.stringify(auth) ||
                JSON.stringify(await read(join(root, "inventory.json"))) !== JSON.stringify(raw) ||
                decide(samples, ports.now(), b.maxWatts, null) !== "cycle"
              )
                throw Error("recovery vetoed");
              signal.throwIfAborted();
              if (!(await claim(root, "fleet", event))) throw Error("recovery in progress");
              try {
                await emit({ ...event, event: "reserved" });
                if (!(await confirmed()) || !(await majority()) || (await paused(root, b.target)) || decide(samples, ports.now(), b.maxWatts, null) !== "cycle")
                  throw Error("reservation expired");
                signal.throwIfAborted();
              } catch (error) {
                await rename(path, join(root, b.target + "." + event.at + ".cancelled"));
                throw error;
              }
            });
            await emit({ ...event, event: "cycle-sent" });
          } catch {
            if (b) {
              history.clear();
              healthySince.delete(b.target);
            }
            snapshots[key(o)] = { at: ports.now(), error: "unavailable-or-uncertain" };
          }
        }
      }),
    );
    const snapshot = { observer: self, at: ports.now(), outlets: snapshots };
    await publish(join(root, self + ".json"), snapshot);
    await emit(snapshot);
    return snapshot;
  };
}
