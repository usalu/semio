import { createHash } from "node:crypto";
import {processPidExistsV1} from "../../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟨️.mjs";
import { execFile } from "node:child_process";
import { closeSync, constants, mkdirSync, openSync, readFileSync, readdirSync, renameSync, rmSync, statSync, writeFileSync, writeSync } from "node:fs";
import { availableParallelism, loadavg } from "node:os";
import { dirname, join } from "node:path";
import { readFile as readFileAsync, readdir as readdirAsync, stat as statAsync } from "node:fs/promises";
import { setTimeout as delay } from "node:timers/promises";
import { localMachineSpeedFactorV1, scaledMillisecondsV1 } from "../../../../🐢️speed/🟨️.mjs";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };

export const TAKE_POLICY_V1 = Object.freeze({ ...schema.definitions.Policy.const });
const TEXTS = schema.definitions.Texts.const;
const LOOKUP_FAULT_KEYS_V1 = Object.keys(schema.definitions.LookupFaultCounts.properties);
const takeDelayV1 = (milliseconds, signal) => delay(milliseconds, undefined, { signal }).catch(error => { if (!signal?.aborted) throw error; });

/** 🪢️ Waits for another lane's look under the observer's cancellation, without taking custody of that look. */
export async function joinTakeLookV1(running, signal) {
  signal.throwIfAborted();
  let abort;
  try {
    return await new Promise((resolve, reject) => {
      abort = () => reject(signal.reason);
      signal.addEventListener("abort", abort, { once: true });
      running.then(resolve, reject);
    });
  } finally {
    signal.removeEventListener("abort", abort);
  }
}

/** ⏱️ The pause before look number `round` (0 is the first) at the cache for records that other machines may have stored meanwhile: it starts at `pollFirstMilliseconds` and grows by `pollGrowthPercent` percent per look up to `pollMaximumMilliseconds`, in integer arithmetic, so every language computes the same numbers.
 * @see ./🧪️tests/🐍️.py */
export function takePollWaitV1(round, policy = TAKE_POLICY_V1) {
  let wait = policy.pollFirstMilliseconds;
  for (let step = 0; step < round && wait < policy.pollMaximumMilliseconds; step++) wait = Math.min(policy.pollMaximumMilliseconds, Math.floor(wait * policy.pollGrowthPercent / 100));
  return Math.min(wait, policy.pollMaximumMilliseconds);
}

/** 🔢 The looks a lane runs at once: the declared `concurrency`, never more than the projects the cut of this process allows at once (a look walks the script closure of its owner, about as much memory as an inference, so 24 uncut looks held 3 GB of live heap). Infinity where the process is not cut.
 * @see ./🧪️tests/🟦️.ts */
export function takeConcurrencyV1(cutConcurrency = Infinity, policy = TAKE_POLICY_V1) {
  return Math.max(1, Math.min(policy.concurrency, cutConcurrency));
}

/** 🪜️ The looks of a take pass at once: the cut that protects the memory of an inference does not apply to a look in full, because a look waits for the fleet cache, the presence batch of the store and the verification of rows, not for memory, and the footprint gate of {@link takeAdmittedV1} bounds what looks hold; so a cut process still runs `lookFloorConcurrency` looks (never more than `concurrency`), and a batch of the presence coalescer then carries that many owners instead of the 3 or 4 that a cut allowed (15 s per batch on the mounted image, 283 batches for 946 asks on a 16 GB worker).
 * @see ./🧪️tests/🟦️.ts */
export function takeLookConcurrencyV1(cutConcurrency = Infinity, policy = TAKE_POLICY_V1) {
  return Math.max(takeConcurrencyV1(cutConcurrency, policy), Math.min(policy.concurrency, policy.lookFloorConcurrency));
}

/** 🛬️ The looks at once of a lane whose owners are not stored here (their records come from the fleet): they wait for the cache and for the presence batch of the mounted image, not for memory, and one batch costs the same for 8 owners and for 48, so the lane runs `fetchConcurrency` looks (never fewer than the look floor); the footprint gate of {@link takeAdmittedV1} still bounds what they hold.
 * @see ./🧪️tests/🛬️fetch-lanes/🟦️.ts */
export function takeFetchConcurrencyV1(cutConcurrency = Infinity, policy = TAKE_POLICY_V1) {
  return Math.max(takeLookConcurrencyV1(cutConcurrency, policy), policy.fetchConcurrency);
}

/** 🚦 A look admitted like an inference: before it starts, the footprint gate of the process (`gate()`, none installed: no wait) settles from its soft share of the grant and holds from its hard share until the footprint falls, so looks never pile up above the memory a plan may take, and a look that finds no other look in flight (`state.flying`, shared by every lane of the pass) is always admitted, so the pass can never starve behind a host that is short of memory (they had no admission at all: a burst of Rust owner looks moved the tree from 0.6 to 4.7 GB in seconds).
 * @see ./🧪️tests/🟦️.ts */
export function takeAdmittedV1(attempt, gate, signal, state = { flying: 0 }) {
  return async (name, parent) => {
    const active = parent === undefined || parent === signal ? signal : signal === undefined ? parent : AbortSignal.any([signal, parent]);
    active?.throwIfAborted();
    if (state.flying > 0) await gate()?.admit(active);
    active?.throwIfAborted();
    state.flying++;
    try { return await attempt(name, active); } finally { state.flying--; }
  };
}

/** 🛤️ The lanes of a take pass: the owners the pools of the fleet say they stored and that are not stored here (`hot`, first: their look finds a record), the owners whose record is stored here (`local`, decided by the CPU of this process) and the others (`remote`, decided by the fleet cache and the network), which run beside each other so that an owner the fleet holds does not wait behind thousands of local looks. Every name is in exactly one lane, in its order; an empty lane is left out.
 * @see ./🧪️tests/🔥️hot-lane */
export function takeLanesV1(names, isPresent, isPublished = () => false) {
  const hot = [], local = [], remote = [];
  for (const name of names) (isPresent(name) ? local : isPublished(name) ? hot : remote).push(name);
  return [hot, local, remote].filter(lane => lane.length > 0);
}

/** 🐘️ The names of a take pass in two groups: the light ones, which run together in the lanes, and the heavy ones (the owners the cost table calls `alone` or `slow`), which are looked at one at a time after every light one has been looked at, each in its order. Every name is in exactly one group.
 * @see ./🧪️tests/🟦️.ts */
export function takeSplitV1(names, isHeavy) {
  const light = [], heavy = [];
  for (const name of names) (isHeavy(name) ? heavy : light).push(name);
  return Object.freeze({ light, heavy });
}

/** 💪️ Whether a machine is large enough never to wait for another: its memory and its cores both reach the declared floor (`strongMemoryMegabytes`, `strongCores`), so the fleet never makes the biggest machine wait for the smallest ones.
 * @see ./🧪️tests/🚦️no-progress/🟦️.ts */
export function takeStrongMachineV1({ memoryMegabytes, cores }, policy = TAKE_POLICY_V1) {
  return memoryMegabytes >= policy.strongMemoryMegabytes && cores >= policy.strongCores;
}

/** 🚦️ A watch over the progress of a read: `check(sign)` is told a value that changes whenever anything moves (owners done, looks, rows), and answers how long nothing moved once that reached `windowMilliseconds`, else undefined.
 * @see ./🧪️tests/🚦️no-progress/🟦️.ts */
export function createProgressWatchV1({ now = () => performance.now(), windowMilliseconds = scaledMillisecondsV1(TAKE_POLICY_V1.noProgressMilliseconds, localMachineSpeedFactorV1()) } = {}) {
  let last, since = now();
  return Object.freeze({
    check(sign) {
      const at = now();
      if (sign !== last) { last = sign; since = at; return undefined; }
      return at - since >= windowMilliseconds ? Object.freeze({ sinceMilliseconds: at - since }) : undefined;
    },
  });
}

/** 🔑️ The facts that count as progress of a read: owners finished, taken, started or parked, rows written, owners done in the ledger, records adopted from other machines, and the processor time of this process and its children while owners run. How often the cache was asked is not among them: a look that found nothing moves no owner. */
export const TAKE_PROGRESS_KEYS_V1 = Object.freeze(["finished", "taken", "cursor", "projectIndex", "deferred", "rows", "done", "producers", "cpu"]);

/** 🧮️ The sign that the progress watch compares: the declared progress facts of `row` in order, every other field ignored (the number of lookups grows by the poll and by the wait for the fleet even while nothing arrives, so it must never reach the sign).
 * @see ./🧪️tests/🪧️tail-report/🟦️.ts */
export function takeProgressSignV1(row) { return TAKE_PROGRESS_KEYS_V1.map(key => row[key] ?? 0).join("|"); }

/** 🪧️ A reporter that speaks at most once per window while the sign stays the same: `check(sign)` answers how long nothing moved the first time that reached `windowMilliseconds` and again after every further window, and starts over at every change of the sign.
 * @see ./🧪️tests/🪧️tail-report/🟦️.ts */
export function createTailReporterV1({ now = () => performance.now(), windowMilliseconds = scaledMillisecondsV1(TAKE_POLICY_V1.tailReportMilliseconds, localMachineSpeedFactorV1()) } = {}) {
  let last, since = now(), told = since;
  return Object.freeze({
    check(sign) {
      const at = now();
      if (sign !== last) { last = sign; since = at; told = at; return undefined; }
      if (at - told < windowMilliseconds || at - since < windowMilliseconds) return undefined;
      told = at;
      return Object.freeze({ sinceMilliseconds: at - since });
    },
  });
}

/** 📋️ The reason of every missing owner, one each and in the order of `names`: `heavy` (the cost table says one owner of this machine can never hold it: only a larger machine of the fleet infers it), `running` (a loop of this read has it, with the seconds), `parked` (set aside until memory is free) or `fleet` (waits for a record another machine stores).
 * @see ./🧪️tests/🪧️tail-report/🟦️.ts */
export function takeMissingRowsV1(names, { never, running, deferred, megabytes, limitMegabytes }) {
  return names.map(name => {
    if (never.has(name)) return Object.freeze({ name, reason: "heavy", megabytes: megabytes?.(name), limitMegabytes });
    if (running.has(name)) return Object.freeze({ name, reason: "running", seconds: running.get(name) });
    if (deferred.has(name)) return Object.freeze({ name, reason: "parked" });
    return Object.freeze({ name, reason: "fleet" });
  });
}

/** ⚖️ What a stall is: `heavy` when something is missing and every missing owner is too large for this machine (the read can only wait for a larger one, so it fails with the typed heavy refusal), else `stalled`.
 * @see ./🧪️tests/🪧️tail-report/🟦️.ts */
export function takeStallKindV1(rows) { return rows.length > 0 && rows.every(row => row.reason === "heavy") ? "heavy" : "stalled"; }

/** 🗣️ The plain text of a read whose owner count did not advance, in one language: the minutes, the owners done, and every group of missing owners with its reason, its numbers and at most `limit` names.
 * @see ./🧪️tests/🪧️tail-report/🟦️.ts */
export function takeTailTextV1(language, { minutes, done, total, rows, pool }, limit = 4) {
  const texts = TEXTS[language], parts = [];
  for (const [reason, key] of [["heavy", "tailHeavy"], ["running", "tailRunning"], ["parked", "tailParked"], ["fleet", "tailFleet"]]) {
    const group = rows.filter(row => row.reason === reason);
    if (group.length === 0) continue;
    const names = group.slice(0, limit).map(row => row.name + (reason === "running" ? " " + Math.round(row.seconds ?? 0) + " s" : "")).join(", ") + (group.length > limit ? ", " + fill(texts.tailMore, { count: group.length - limit }) : "");
    parts.push(fill(texts[key], { count: group.length, names, megabytes: Math.max(0, ...group.map(row => row.megabytes ?? 0)), limit: group[0].limitMegabytes ?? 0 }));
  }
  const own = pool === undefined ? "" : " " + fill(texts.tailPool, { state: pool.state, children: pool.children, running: pool.running, rate: pool.ownersPerMinute, reason: pool.text?.[language] ?? "" }).trim();
  return fill(texts.tail, { minutes, done, total, count: rows.length, groups: parts.join("; ") }) + own;
}

/** ⏱️ The CPU time in milliseconds of a `ps` time column (`[dd-][hh:]mm:ss[.cc]`), 0 where it cannot be read. */
export function takeCpuMillisecondsV1(text) {
  const [days, clock] = String(text).includes("-") ? String(text).split("-") : ["0", String(text)];
  const seconds = clock.split(":").reduce((sum, part) => sum * 60 + Number(part), 0);
  return Number.isFinite(seconds) && Number.isFinite(Number(days)) ? Math.round((Number(days) * 86400 + seconds) * 1000) : 0;
}

/** 🌳️ The CPU milliseconds of every process below `root` in the table `rows` (`{pid, parent, milliseconds}`), the root itself left out. */
export function takeTreeCpuMillisecondsV1(rows, root) {
  const children = new Map();
  for (const row of rows) children.set(row.parent, [...children.get(row.parent) ?? [], row]);
  let sum = 0;
  const seen = new Set([root]), queue = [root];
  while (queue.length > 0) for (const row of children.get(queue.shift()) ?? []) if (!seen.has(row.pid)) { seen.add(row.pid); sum += row.milliseconds; queue.push(row.pid); }
  return sum;
}

/** 📸️ The CPU milliseconds that the child processes of this process (the owner children of the farm and of the pool) have used so far, read from the process table of the operating system (`ps` on macOS and Linux, CIM on Windows); undefined where it cannot be read.
 * @see ./🧪️tests/🚦️no-progress/🟦️.ts */
export function takeChildrenCpuV1(root = process.pid, run = execFile) {
  const windows = process.platform === "win32";
  const [command, args] = windows ? ["powershell", ["-NoProfile", "-Command", "Get-CimInstance Win32_Process | ForEach-Object { \"$($_.ProcessId) $($_.ParentProcessId) $([math]::Round(($_.UserModeTime + $_.KernelModeTime) / 10000))\" }"]] : ["ps", ["-A", "-o", "pid=,ppid=,time="]];
  return new Promise(resolve => {
    try {
      run(command, args, { timeout: 5000, windowsHide: true }, (error, out) => {
        if (error) return resolve(undefined);
        const rows = String(out).split(/\r?\n/u).map(line => line.trim().split(/\s+/u)).filter(parts => parts.length >= 3).map(([pid, parent, time]) => ({ pid: Number(pid), parent: Number(parent), milliseconds: windows ? Number(time) : takeCpuMillisecondsV1(time) }));
        resolve(takeTreeCpuMillisecondsV1(rows, root));
      });
    } catch { resolve(undefined); }
  });
}

/** 🥁️ The CPU milliseconds this process itself has used so far (user and system time): an owner inferred in this process (the farm declined it, so one thread walks its closure) shows no row for as long as that walk runs, and what that thread burns is progress as much as what a child burns.
 * @see ./🧪️tests/🚦️no-progress/🟦️.ts */
export function takeOwnCpuV1(usage = process.cpuUsage()) { return (usage.user + usage.system) / 1000; }

/** 🪵️ The CPU milliseconds of the work of a read: its child processes and this process itself; undefined where the children cannot be read.
 * @see ./🧪️tests/🚦️no-progress/🟦️.ts */
export async function takeWorkCpuV1(root = process.pid, run = execFile, usage = undefined) {
  const children = await takeChildrenCpuV1(root, run);
  return (children ?? 0) + takeOwnCpuV1(usage ?? process.cpuUsage());
}

/** 📈️ How many times longer than on an idle host a process may stay silent: the load average per core (1 on or below one runnable thread per core), never above `loadStretchMaximum`; a starved process is not a stuck one.
 * @see ./🧪️tests/🚦️no-progress/🟦️.ts */
export function takeLoadStretchV1(load, cores, policy = TAKE_POLICY_V1) {
  const perCore = Number.isFinite(load) && Number.isFinite(cores) && cores > 0 ? load / cores : 0;
  return Math.min(policy.loadStretchMaximum, Math.max(1, perCore));
}

/** 🕰️ The window without progress on an idle host of this speed: the authored `noProgressMilliseconds` times the speed factor of this machine. */
export function takeNoProgressWindowV1() { return scaledMillisecondsV1(TAKE_POLICY_V1.noProgressMilliseconds, localMachineSpeedFactorV1()); }

/** 🌡️ The load average of the last minute and the cores of this host, the input of `takeLoadStretchV1` and `takeStopVerdictV1`. */
export function takeHostLoadV1() { return Object.freeze({ load: loadavg()[0], cores: availableParallelism() }); }

/** ⚖️ Whether a silent read stops now: never before the window stretched by the host load, always at the hard ceiling (`ceiling`), else only when the work used no CPU between two samples (below `stuckCpuMilliseconds`) while the host has idle CPU (`starved` and `alive` extend, `stuck` stops).
 * @see ./🧪️tests/🚦️no-progress/🟦️.ts */
export function takeStopVerdictV1({ silentMilliseconds, windowMilliseconds, load, cores, cpuDeltaMilliseconds }, policy = TAKE_POLICY_V1) {
  if (silentMilliseconds >= policy.noProgressCeilingMilliseconds) return Object.freeze({ stop: true, reason: "ceiling" });
  if (silentMilliseconds < windowMilliseconds * takeLoadStretchV1(load, cores, policy)) return Object.freeze({ stop: false, reason: "stretched" });
  if (Number.isFinite(cpuDeltaMilliseconds) && cpuDeltaMilliseconds >= policy.stuckCpuMilliseconds) return Object.freeze({ stop: false, reason: "alive" });
  const idle = cores > 0 && load / cores * 100 < policy.idleLoadPercentPerCore;
  return idle ? Object.freeze({ stop: true, reason: "stuck" }) : Object.freeze({ stop: false, reason: "starved" });
}

/** 🚧️ The owners of the quarantine file `path` that are still quarantined at `now` (names), none where the file is missing or unreadable. */
export function takeQuarantineReadV1(path, now = Date.now(), policy = TAKE_POLICY_V1) {
  try {
    const rows = JSON.parse(readFileSync(path, "utf8"));
    return Array.isArray(rows) ? rows.filter(row => typeof row?.name === "string" && now - row.at < policy.quarantineMilliseconds).map(row => row.name) : [];
  } catch { return []; }
}

/** 🚧️ Quarantines `names` in the file `path` (atomically, temp file and rename), keeping the rows that are still valid: the next pass runs them last and alone in a child instead of in the parent. */
export function takeQuarantineWriteV1(path, names, reason, now = Date.now(), policy = TAKE_POLICY_V1) {
  try {
    let rows = [];
    try { rows = JSON.parse(readFileSync(path, "utf8")); } catch {}
    const kept = (Array.isArray(rows) ? rows : []).filter(row => typeof row?.name === "string" && now - row.at < policy.quarantineMilliseconds && !names.includes(row.name));
    const temp = path + "." + process.pid + ".tmp";
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(temp, JSON.stringify([...kept, ...names.map(name => ({ name, at: now, reason }))]));
    renameSync(temp, path);
    return true;
  } catch { return false; }
}

/** 🔥️ A sign of CPU progress for the watch: `tick()` reads the CPU of the children and answers a count that grows by one whenever they used at least `cpuProgressPercent` percent of one core since the last tick, so owners that run and compute are progress and owners that hang or wait for nothing are not (an unreadable sample counts as no progress).
 * @see ./🧪️tests/🚦️no-progress/🟦️.ts */
export function createCpuProgressV1({ sample, now = () => performance.now(), policy = TAKE_POLICY_V1, stretch = () => 1 }) {
  let previous, at = now(), count = 0, delta;
  return Object.freeze({
    async tick() {
      const used = await sample(), time = now();
      delta = used !== undefined && previous !== undefined ? used - previous : undefined;
      if (delta !== undefined && time > at && delta * 100 * Math.max(1, stretch()) >= (time - at) * policy.cpuProgressPercent) count++;
      if (used !== undefined) previous = used;
      at = time;
      return count;
    },
    delta() { return delta; },
  });
}

/** 🗣️ The plain text of a read that stopped for lack of progress, in one language: how long nothing moved, how many owners are done, which run and what the read waits on. */
export function takeNoProgressTextV1(language, fields) { return fill(TEXTS[language].noProgress, fields); }

/** 🔒️ The outcomes that decide an owner: once an owner is present, fetched or inferred a later look that finds it stale or missing (the look of the take pass runs beside the inference of the same owner) never takes it back, so a ledger never shows an owner as stale that this read already has. */
const DECIDED_V1 = Object.freeze(["present", "fetched", "inferred"]);

/** 📒️ What a reader knows about its owners while it resolves them: the outcome of every look, which owners it published as wanted for the fleet and how many run here; the counts it reports and the line in both languages. An owner counts once, by its last outcome. */
export function createTakeLedgerV1(total) {
  const states = new Map(), wanted = new Set();
  let running = 0;
  const count = outcome => { let sum = 0; for (const state of states.values()) if (state === outcome) sum++; return sum; };
  const counts = () => {
    const present = count("present"), fetched = count("fetched"), here = count("inferred"), stale = count("stale");
    return Object.freeze({ total, present, fetched, here, stale, running, wanted: wanted.size, done: present + fetched + here, missing: total - present - fetched - here });
  };
  return Object.freeze({
    mark(name, outcome) { if (!DECIDED_V1.includes(outcome) && DECIDED_V1.includes(states.get(name))) return; states.set(name, outcome); if (outcome === "present" || outcome === "fetched" || outcome === "inferred") wanted.delete(name); },
    want(names) { for (const name of names) if (!["present", "fetched", "inferred"].includes(states.get(name))) wanted.add(name); },
    run(delta) { running = Math.max(0, running + delta); },
    state(name) { return states.get(name); },
    counts,
    line(language) { return fill(TEXTS[language].progress, counts()); },
    staleRowLine(language, name, row) { const texts = TEXTS[language]; return fill(texts.staleRow, { name, kind: row.kind, path: row.path, fact: row.fact, digests: row.recorded === undefined ? "" : fill(texts.staleDigests, { recorded: row.recorded, current: row.current ?? "-" }), why: row.why === undefined ? "" : (language === "de" ? "; Grund: " : "; reason: ") + row.why }); },
    staleLine(language, name) { return fill(TEXTS[language].staleOwner, { name, count: counts().stale }); },
    waveLine(language) { const row = counts(); return fill(TEXTS[language].wave, row); },
  });
}

const fill = (text, values) => text.replace(/\{(\w+)\}/gu, (_all, name) => String(values[name] ?? 0));

/** ⏳️ The outcome of one look, or "miss" when it has not answered within `milliseconds` and fewer than `maximum` looks set aside this way still run (`state.count`): the look itself goes on (an inference of the owner joins it), only the lane stops waiting for it, so one owner whose look waits for a grant, a slow record or a refusing cache never holds a lane, and the set-aside looks are bounded. */
export async function takeBoundedLookV1(look, milliseconds, state = { count: 0 }, maximum = TAKE_POLICY_V1.abandonedLooksMaximum) {
  if (state.count >= maximum) return await look;
  let timer;
  const late = Symbol("late"), first = await Promise.race([look, new Promise(resolve => { timer = setTimeout(() => resolve(late), milliseconds); timer.unref?.(); })]).finally(() => clearTimeout(timer));
  if (first !== late) return first;
  state.count++;
  look.then(() => { state.count--; }, () => { state.count--; });
  return "miss";
}

/** 🔍️ Looks at every name with `concurrency` workers, once, and again (up to `faultRetries` times, after `faultWaitMilliseconds`) those whose look the cache did not answer (`fault`); answers the outcome of every name. `attempt(name)` answers "present", "fetched", "stale", "miss" or "fault"; a fault that remains is a "miss" (the caller infers or waits for it, the fleet decides nothing), and so is a look that did not answer within `lookMaximumMilliseconds` ({@link takeBoundedLookV1}, `abandoned` shared by the lanes of one pass). Never throws for an attempt that throws: that name is a miss. `signal` stops the pass early (names not looked at are absent from the answer). */
export async function takePassV1({ names, attempt, concurrency = TAKE_POLICY_V1.concurrency, faultRetries = TAKE_POLICY_V1.faultRetries, faultWaitMilliseconds = TAKE_POLICY_V1.faultWaitMilliseconds, lookMaximumMilliseconds = TAKE_POLICY_V1.lookMaximumMilliseconds, abandoned = { count: 0 }, abandonedMaximum = TAKE_POLICY_V1.abandonedLooksMaximum, sleep = takeDelayV1, signal, mark = () => {} }) {
  const outcomes = new Map();
  let pending = [...names];
  for (let round = 0; round <= faultRetries && pending.length > 0 && signal?.aborted !== true; round++) {
    if (round > 0) await sleep(faultWaitMilliseconds * 2 ** (round - 1), signal);
    const faulted = [];
    let next = 0;
    await Promise.all(Array.from({ length: Math.min(concurrency, pending.length) }, async () => {
      while (next < pending.length && signal?.aborted !== true) {
        const name = pending[next++];
        let outcome;
        try { outcome = await takeBoundedLookV1(attempt(name, signal), lookMaximumMilliseconds, abandoned, abandonedMaximum); } catch { if (signal?.aborted) return; outcome = "miss"; }
        if (signal?.aborted) return;
        if (outcome === "fault" && round < faultRetries) { faulted.push(name); continue; }
        outcomes.set(name, outcome === "fault" ? "miss" : outcome);
        mark(name, outcomes.get(name));
      }
    }));
    pending = faulted;
  }
  return outcomes;
}

/** 🔒️ The claims of the owners that loads of one checkout infer at the same time (a follower load runs beside the leader after the bounded wait, and an owner the leader started but has not stored would be inferred twice): `claim(stem)` creates `<directory>/<stem>.json` with `wx` (`{version,pid,startMs}`), answers `granted`, and answers `running` while another claim file names a live process younger than `staleMilliseconds`; a dead or stale claim is taken over by renaming it away first (one process wins the rename), `release(stem)` removes the claim this process holds. A claim that cannot be written or read never blocks: the owner is then inferred (`granted`), as without claims.
 * @see ./🧪️tests/🔒️claims/🟦️.ts */
export function createOwnerClaimsV1({ directory, pid = process.pid, now = Date.now, alive = value => processPidExistsV1(value), staleMilliseconds = TAKE_POLICY_V1.claimStaleMilliseconds }) {
  const held = new Set(), file = stem => join(directory, stem + ".json");
  const create = stem => { const fd = openSync(file(stem), constants.O_WRONLY | constants.O_CREAT | constants.O_EXCL); try { writeSync(fd, JSON.stringify({ version: 1, pid, startMs: now() })); } finally { closeSync(fd); } held.add(stem); return "granted"; };
  return Object.freeze({
    claim(stem) {
      try {
        mkdirSync(directory, { recursive: true });
        if (held.has(stem)) return "granted";
        try { return create(stem); } catch (error) { if (error?.code !== "EEXIST") return "granted"; }
        let row; try { row = JSON.parse(readFileSync(file(stem), "utf8")); } catch { row = undefined; }
        if (row !== undefined && Number.isSafeInteger(row.pid) && row.pid !== pid && alive(row.pid) && now() - row.startMs < staleMilliseconds) return "running";
        const away = file(stem) + "." + pid + "." + now() + ".stale";
        try { renameSync(file(stem), away); } catch { return "running"; }
        try { rmSync(away, { force: true }); } catch {}
        try { return create(stem); } catch { return "running"; }
      } catch { return "granted"; }
    },
    release(stem) { if (!held.delete(stem)) return; try { rmSync(file(stem), { force: true }); } catch {} },
  });
}

/** 🔒️ What a reader does before it infers an owner: it holds the claim of the owner (`release` frees it when the inference ends) or, while another load runs the owner, looks for the record that load stores (`look` answers "present" or "fetched" when it arrived) every `pollMilliseconds` and takes it; a stale or dead claimant ends the wait because its claim is taken over.
 * @see ./🧪️tests/🔒️claims/🟦️.ts */
export async function takeClaimedV1({ name, stem, claims, look, signal, sleep = takeDelayV1, pollMilliseconds = TAKE_POLICY_V1.claimPollMilliseconds }) {
  for (;;) {
    signal?.throwIfAborted();
    if (claims.claim(stem) === "granted") return Object.freeze({ release: () => claims.release(stem) });
    let outcome; try { outcome = await look(name); } catch { outcome = undefined; }
    if (outcome === "present" || outcome === "fetched") return Object.freeze({ outcome });
    await sleep(pollMilliseconds, signal);
  }
}

/** 🔑️ The eight hex digits that name, in a `pool-published-<wave>-<key>.txt` file, the globals (project authority, registry digest, command revision, late) the records of that wave were keyed with: a record is only fetchable under the key of its own globals, so a reader that lists the owners of a wave with other globals (453 waves in a day, 20 of them younger than two hours, 1880 owners listed, 1 adopted, 2584 missed on the coordinator) looks at names that can only miss.
 * @see ./🧪️tests/📣️published/🟦️.ts */
export function fleetGlobalsKeyV1(globals) { return createHash("sha256").update(JSON.stringify(globals)).digest("hex").slice(0, 8); }

/** 📣️ The names of the owners that the pools of the fleet say they stored, of the waves whose globals are `globals` (every wave when none are given): every pool child appends the name to `pool-published-<wave>.txt` below its origin in the shared store, so a reader finds them with one directory read per origin and looks at those first instead of rotating through thousands of owners. Files older than `publishedMaximumAgeMilliseconds` and everything unreadable count for nothing. Every probe is asynchronous with at most `publishedScanConcurrency` in flight: the store holds thousands of these files and a synchronous scan of them held the main thread of a read for seconds per scan on a loaded worker (W14). The names come newest first: the last line of every file, then the one before it, a newer file first.
 * @see ./🧪️tests/📣️published/🟦️.ts */
export async function fleetPublishedNamesV1(store, now = Date.now(), policy = TAKE_POLICY_V1, globals) {
  const names = new Set();
  if (typeof store !== "string" || store === "") return names;
  const key = globals === undefined ? undefined : fleetGlobalsKeyV1(globals), base = join(store, "v1", "origins");
  let origins = [];
  try { origins = await readdirAsync(base); } catch { return names; }
  const files = (await Promise.all(origins.map(async origin => { try { return (await readdirAsync(join(base, origin))).filter(file => { const found = /^pool-published-[0-9a-f]+(?:-([0-9a-f]{8}))?\.txt$/u.exec(file); return found !== null && (key === undefined || found[1] === key); }).map(file => join(base, origin, file)); } catch { return []; } }))).flat();
  const rows = [];
  let next = 0;
  const lane = async () => { while (next < files.length) { const file = files[next++]; try { const written = (await statAsync(file)).mtimeMs; if (now - written > policy.publishedMaximumAgeMilliseconds) continue; const lines = (await readFileAsync(file, "utf8")).split("\n").filter(line => line !== ""); lines.forEach((name, at) => rows.push({ name, behind: lines.length - at, written })); } catch {} } };
  await Promise.all(Array.from({ length: Math.min(policy.publishedScanConcurrency, files.length) }, lane));
  for (const row of rows.sort((a, b) => a.behind - b.behind || b.written - a.written)) names.add(row.name);
  return names;
}

/** 🔁️ Looks again at the cache for the owners that are still missing, with a growing pause: `queue()` names the owners not started yet (a batch of at most `pollBatch` of them is looked at, rotating, so every owner gets its turn), `attempt(name)` answers like in {@link takePassV1}; a record that appeared is reported to `arrived(name, outcome)` and resets the pause. The owners the fleet lists come first, in its order, those that never missed before the others. With `hotOnly` only they are looked at, every `pollFirstMilliseconds`, as many at once as `concurrency`, and nothing is rotated through. Stops when `stop()` is true or `signal` aborts; answers how many looks it made and how many records arrived. */
export async function takePollV1({ queue, attempt, arrived, stop, signal, hot, hotOnly = false, now = Date.now, concurrency, sleep = takeDelayV1, policy = TAKE_POLICY_V1 }) {
  let round = 0, offset = 0, looks = 0, found = 0;
  const missedAt = new Map(), misses = new Map(), longest = policy.adoptStaleMilliseconds ?? 0;
  const pauseOf = (name, outcome) => {
    if (outcome === "stale") return longest;
    if (outcome !== "miss" || !hotOnly) return 0;
    const missed = (misses.get(name) ?? 0) + 1;
    misses.set(name, missed);
    return Math.min(longest, policy.hotRetryMilliseconds * (2 ** Math.min(missed - 1, 20) - 1));
  };
  while (stop() !== true && signal?.aborted !== true) {
    const listed = () => { const published = hot?.(); if (published === undefined || published.size === 0) return []; const open = new Set(queue()), at = now(); return [...published].filter(name => open.has(name) && at - (missedAt.get(name) ?? -Infinity) >= policy.hotRetryMilliseconds).sort((a, b) => (misses.get(a) ?? 0) - (misses.get(b) ?? 0)); };
    await sleep(hotOnly || listed().length > 0 ? policy.pollFirstMilliseconds : takePollWaitV1(round, policy), signal);
    if (stop() === true || signal?.aborted === true) break;
    const names = queue(), first = listed(), batch = first.slice(0, hotOnly ? Math.min(policy.pollBatch, concurrency ?? policy.pollBatch) : policy.pollBatch);
    if (names.length === 0 || hotOnly && batch.length === 0) { round++; continue; }
    if (batch.length === 0) {
      offset %= names.length;
      batch.push(...names.slice(offset, offset + policy.pollBatch));
      if (batch.length < policy.pollBatch) batch.push(...names.slice(0, Math.min(names.length - batch.length, policy.pollBatch - batch.length)));
      offset += policy.pollBatch;
    }
    let hit = 0, next = 0;
    await Promise.all(Array.from({ length: Math.min(concurrency ?? takeConcurrencyV1(Infinity, policy), batch.length) }, async () => {
      while (next < batch.length && stop() !== true && signal?.aborted !== true) {
        const name = batch[next++];
        looks++;
        let outcome;
        try { outcome = await attempt(name, signal); } catch { continue; }
        if (signal?.aborted) return;
        if (outcome === "present" || outcome === "fetched") { hit++; found++; await arrived(name, outcome); }
        else missedAt.set(name, now() + pauseOf(name, outcome));
      }
    }));
    round = hit > 0 ? 0 : round + 1;
  }
  return Object.freeze({ looks, found });
}

/** 📊️ What the adopt and poll path of a read did, by outcome, so that a read that adopts few records of a fleet that stored many says where the others went: the owners the fleet listed, the looks (by the lane that asked: the adopt loop, the look before a local inference, the pass), what each look answered (fetched, present, stale by the kind of its first failing row, incomplete, missed, faulted), the listed owners it did not look at because they were inferring here, the waits of looks at the memory gate and the owners inferred here although listed. An owner counts once as listed and once as skipped; every look counts.
 * @see ./🧪️tests/📊️adopt-counters */
export function createAdoptCountersV1() {
  const lookupFaults = Object.fromEntries(LOOKUP_FAULT_KEYS_V1.map(key => [key, 0])), faultedOwners = new Map();
  let cancelled = 0;
  const addFault = key => { lookupFaults[key] = Math.min(Number.MAX_SAFE_INTEGER, lookupFaults[key] + 1); };
  const listed = new Set(), skipped = new Set(), staleKinds = new Map(), sum = { looks: 0, adoptLooks: 0, inferLooks: 0, passLooks: 0, fetched: 0, present: 0, stale: 0, incomplete: 0, miss: 0, fault: 0, gateWaits: 0, gateMilliseconds: 0, inferredListed: 0 };
  const lookups = () => Object.freeze({ misses: Math.min(Number.MAX_SAFE_INTEGER, sum.miss), cancelled, faults: Object.freeze({ ...lookupFaults }) });
  const faulted = () => Object.freeze({ total: faultedOwners.size, first: Object.freeze([...faultedOwners.values()].slice(0, TAKE_POLICY_V1.faultedOwnersMaximum)) });
  const counts = () => Object.freeze({ listed: listed.size, ...sum, adopted: sum.fetched + sum.present, skippedInferring: skipped.size, gateSeconds: Math.round(sum.gateMilliseconds / 1000), staleKinds: Object.freeze(Object.fromEntries([...staleKinds].sort())) });
  return Object.freeze({
    list(names) { for (const name of names) listed.add(name); },
    look(lane) { sum.looks++; if (lane === "adopt") sum.adoptLooks++; else if (lane === "infer") sum.inferLooks++; else sum.passLooks++; },
    outcome(outcome, reason, subject) {
      if (outcome === "cancelled") { cancelled = Math.min(Number.MAX_SAFE_INTEGER, cancelled + 1); return; }
      if (outcome === "fault") {
        const key = typeof reason === "string" && Object.hasOwn(lookupFaults, reason) ? reason : "unknown";
        addFault(key);
        if (typeof subject?.owner === "string" && !faultedOwners.has(subject.owner)) faultedOwners.set(subject.owner, Object.freeze({ owner: subject.owner, reason: key, ...key === "other" ? { code: subject.code ?? "", message: subject.message ?? "" } : {} }));
      }
      if (["fetched", "present", "stale", "incomplete", "miss", "fault"].includes(outcome)) sum[outcome]++;
    },
    staleRow(kind) { const key = typeof kind === "string" && kind !== "" ? kind : "unnamed"; staleKinds.set(key, (staleKinds.get(key) ?? 0) + 1); },
    skipInferring(name) { skipped.add(name); },
    gateWait(milliseconds) { sum.gateWaits++; sum.gateMilliseconds += milliseconds; },
    inferredListed() { sum.inferredListed++; },
    counts,
    summary: () => ({ listed: listed.size, looks: sum.looks, present: sum.present, fetched: sum.fetched, stale: sum.stale, incomplete: sum.incomplete, miss: sum.miss, fault: sum.fault, inferredListed: sum.inferredListed }),
    lookups,
    faulted,
    line(language) {
      const row = counts(), { faults } = lookups(), texts = TEXTS[language], { total, first } = faulted();
      const tally = counts => Object.entries(counts).filter(([, count]) => count > 0).map(([kind, count]) => kind + " " + count).join(", ") || "-";
      return fill(texts.adopt, { ...row, staleKinds: tally(row.staleKinds), faultKinds: tally(faults), faultOwners: total === 0 ? "" : fill(texts.faultOwners, { count: first.length, total, owners: first.map(faultedOwnerTextV1).join(", ") }), cancelled });
    },
  });
}

/** 📣️ The structured event of one owner whose stored record did not hold: the first moved row with its recorded and current digest and the sentence in both languages, as the schema `StaleRowEvent` defines it (`source` is `take` in the take pass, `infer` in the inference of the owner).
 * @see ./🧪️tests/🏷️stale-event */
export function staleRowEventV1(name, source, row, ledger) {
  return Object.freeze({ owner: name, source, kind: row.kind, path: row.path, ...(row.fact === undefined ? {} : { fact: row.fact }), recorded: row.recorded ?? "-", current: row.current ?? "-", ...(row.why === undefined ? {} : { why: row.why }), text: Object.freeze({ en: ledger.staleRowLine("en", name, row), de: ledger.staleRowLine("de", name, row) }) });
}

/** 🏷️ The sentence part of one faulted owner: its name and reason, and for `other` the code and the head of the message. */
const faultedOwnerTextV1 = row => row.owner + " (" + row.reason + (row.reason === "other" ? " " + row.code + (row.message === "" ? "" : ": " + row.message) : "") + ")";

/** 🏷️ The typed reason of a failure of one look that is not a take miss, as the schema `LookupFaultCounts` lists it: the farm refusing the look, a deferred owner, a store that changed, else `other` (kept with its code and the head of its message). */
export function lookFaultReasonV1(error) {
  if (error?.code === "graph.farm-job-failed") return "farm-job";
  if (error?.code === "BUILD_OWNER_DEFERRED") return "owner-deferred";
  if (error?.code === "BUILD_STORE_CHANGED" || error?.storeChanged === true) return "store-changed";
  return "other";
}

/** 🏷️ The owner, the code and the head of the message (one line, bounded) that name a faulted look. */
function lookFaultSubjectV1(error, owner) {
  const code = typeof error?.code === "string" && error.code !== "" ? error.code : typeof error?.name === "string" && error.name !== "" ? error.name : typeof error;
  const text = typeof error?.message === "string" ? error.message : typeof error === "string" ? error : "";
  return { owner, code: code.slice(0, 80), message: text.replace(/\s+/gu, " ").trim().slice(0, TAKE_POLICY_V1.faultMessageCharacters) };
}

/** 🩺️ Counts one unsuccessful look by a typed reason (see {@link lookFaultReasonV1}), names its owner, and lets the take pass move on when the exchange is already unavailable.
 * @see ./🧪️tests/📊️adopt-counters */
export function recordTakeLookFailureV1(error, counters, cancelled, owner) {
  if (cancelled) { counters.outcome("cancelled"); return "miss"; }
  if (error?.code !== "BUILD_TAKE_MISS") { counters.outcome("fault", lookFaultReasonV1(error), lookFaultSubjectV1(error, owner)); return "miss"; }
  const seen = error.outcome, result = seen === "fetched" ? "stale" : seen === "fault" ? "fault" : "miss";
  const faulted = seen !== "incomplete" && (error.lookupFault !== undefined || result === "fault");
  counters.outcome(seen === "incomplete" ? "incomplete" : faulted ? "fault" : result, faulted ? error.lookupFault ?? "other" : undefined, faulted ? lookFaultSubjectV1(error, owner) : undefined);
  return seen === "fault" && error.lookupFault === "unavailable" ? "miss" : result;
}

/** 🔥️ The names the fleet lists as stored, scanned from the shared store in the background at most once per `hotNamesMilliseconds` after the previous scan ENDED (the owner loop asks for every owner it meets): an ask answers the names of the last finished scan at once and never waits for a scan, the first scan starts when the reader is created, one scan runs at a time and a failed scan keeps the names known; `settled()` resolves when the scan in flight has ended. A scan that started its interval at its own beginning made a scan longer than the interval run back to back on a loaded worker (W14).
 * @see ./🧪️tests/📊️adopt-counters/🟦️.ts */
export function createHotNamesV1({ read, counters, now = Date.now, policy = TAKE_POLICY_V1 }) {
  let names = new Set(), at = -Infinity, flight;
  const refresh = () => { if (flight !== undefined || now() - at < policy.hotNamesMilliseconds) return; flight = Promise.resolve().then(read).then(found => { names = found; counters?.list(found); }, () => {}).finally(() => { at = now(); flight = undefined; }); };
  const hot = () => { refresh(); return names; };
  hot.settled = () => flight ?? Promise.resolve();
  refresh();
  return hot;
}

/** 🥇️ The decision before a local inference of one owner: an owner the fleet lists as stored is not inferred here while its look is pending: it is looked at first (the look is the cheap path to its record, and one in flight is shared) and counts as adopted when the look takes or fetches the record; an owner that is not listed, or whose look finds the record stale, missed, incomplete or faulted, is inferred as before. Answers `"fetched"`, `"present"` or `undefined` (infer).
 * @see ./🧪️tests/🥇️before-infer */
export async function takeBeforeInferV1({ name, listed, taken, look, counters }) {
  if (taken.has(name)) return "present";
  if (listed(name) !== true) return undefined;
  let outcome;
  try { outcome = await look(name); } catch { outcome = undefined; }
  if (outcome === "present" || outcome === "fetched") return outcome;
  counters?.inferredListed();
  return undefined;
}

/** 🎣️ The take pass of a read that adopts before it looks: beside the lanes of `takePassV1` (own looks, slow under load) an adopt loop (`takePollV1` with `hotOnly`, `adoptConcurrency` looks at once, each owner again after `adoptRetryMilliseconds`) looks at every undecided owner that the fleet lists as stored as soon as it is listed, so a record the fleet delivers is taken within one poll of its publication and never waits for the lanes; the loop ends with the lanes or when `stop()` says every owner is decided. Answers what the adopt loop did.
 * @see ./🧪️tests/🎣️fetch-first/🟦️.ts */
export async function takeFetchFirstV1({ lanes, heavy = [], concurrency = TAKE_POLICY_V1.concurrency, fetchConcurrency = concurrency, fetches = () => false, attempt, adoptAttempt = attempt, signal, mark = () => {}, hot, queue, arrived, stop = () => false, now, sleep, policy = TAKE_POLICY_V1 }) {
  const abandoned = { count: 0 }, bound = { lookMaximumMilliseconds: policy.lookMaximumMilliseconds, abandoned, abandonedMaximum: policy.abandonedLooksMaximum };
  const adopting = new AbortController(), abort = signal === undefined ? adopting.signal : AbortSignal.any([signal, adopting.signal]);
  const adopt = takePollV1({ hot, hotOnly: true, queue, attempt: adoptAttempt, arrived, stop, signal: abort, now, sleep, concurrency: Math.min(policy.adoptConcurrency, Math.max(concurrency, fetchConcurrency)), policy: { ...policy, hotRetryMilliseconds: policy.adoptRetryMilliseconds } }).catch(() => Object.freeze({ looks: 0, found: 0 }));
  try {
    await Promise.all(lanes.map(lane => takePassV1({ names: lane, concurrency: fetches(lane) ? fetchConcurrency : concurrency, attempt, signal, mark, ...bound })));
    await takePassV1({ names: heavy, concurrency: 1, attempt, signal, mark, ...bound });
   } finally { adopting.abort(); await adopt; }
  return adopt;
}

/**
 * 🚀️ Runs the take pass and the inference of the owners beside each other, so that a reader never waits for the fleet or for the warm pass before it infers: `release()` opens the inference when the take pass ends or `releaseMilliseconds` after the start, whichever comes first, and `stopWarm()` stops the warm pass at that moment (its children are the ones the inference needs); `infer()` is called at the release and `end()` tells the pass that nothing is left to take. The pass and the warm pass are awaited at the end; a failing inference wins over a failing pass, a failing pass is rethrown.
 * @see ./🧪️tests/🚀️release/🟦️.ts
 */
export async function runTakeBesideInferV1({ take, warm, stopWarm, release, infer, end, releaseMilliseconds = TAKE_POLICY_V1.releaseMilliseconds, sleep = takeDelayV1 }) {
  const waiting = new AbortController();
  let open = false, opening;
  const gate = new Promise(resolve => { opening = resolve; });
  const opened = () => { if (open) return; open = true; waiting.abort(); try { stopWarm?.(); release(); } finally { opening(); } };
  const timer = sleep(releaseMilliseconds, waiting.signal).then(opened);
  const taking = (async () => { try { await take(); } finally { opened(); } })(), warming = warm === undefined ? Promise.resolve() : (async () => warm())();
  const settled = Promise.allSettled([taking, warming, timer]);
  let failure, failed = false;
  try { await gate; await infer(); } catch (error) { failure = error; failed = true; }
  try { end?.(); } finally { opened(); }
  const [passed] = await settled;
  if (failed) throw failure;
  if (passed.status === "rejected") throw passed.reason;
}
