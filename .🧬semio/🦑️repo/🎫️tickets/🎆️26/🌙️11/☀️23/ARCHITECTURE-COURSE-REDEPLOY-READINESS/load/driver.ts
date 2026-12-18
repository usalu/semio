/** 🏋️ Load driver of the proctor for a class of 100 learners: the real quiz client (`ProctorClient`) and the real presence wire over Node's own `fetch` and `WebSocket`.
 * Phases: `lecture` (whole lectures of the capacity gate's learner, one Wi-Fi drop in the middle), `burst` (everyone signs up, starts, answers and submits at the same instant), `presence` (state pushes at the client's cadence and two reconnect storms, convergence timed by an observer).
 * Usage: node driver.ts --base http://127.0.0.1:8795 --pid <proctor pid> --data <dir> --label <name> [--learners 100] [--scale 0.2] [--phases lecture,burst,presence] [--out <file>] */
import { existsSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { parseArgs } from "node:util";
import { spawn } from "node:child_process";

const ROOT = resolve(import.meta.dirname, "../../../../../../../..");
const CAPACITY = join(ROOT, "🎓️teaching/🛂️proctor/🧪️tests/🏋️capacity");
const { lecture, answerOf } = await import(join(CAPACITY, "🎒️hall-learner/🟦️.ts"));
const { Room, pause, transport, forwarded } = await import(join(CAPACITY, "🚚️transport/🟦️.ts"));
const { measurements, record, fail, rows, percentile, HALL, SITE, GIVE_UP_MS } = await import(join(CAPACITY, "📊️settings-and-measurements/🟦️.ts"));
const { residentMebibytes, processorSeconds } = await import(join(CAPACITY, "🖥️proctor-process/🟦️.ts"));
const { ProctorClient, newId } = await import(join(ROOT, "🧰️framework/🛍️products/📚️course/🎯️targets/⚛️react/🔨️modules/🛂️proctor/🟦️.ts"));
const { rosterScope, learnerTag } = await import(join(ROOT, "🧰️framework/🛍️products/📚️course/📦️packages/🟦️typescript/🟦️.ts"));
const { PRESENCE_PROTOCOL } = await import(join(ROOT, "🧰️framework/🛍️products/🖥️server/📦️packages/🟦️typescript/🧬️wire-types/🟦️.ts"));
const { presenceSocketUrl } = await import(join(ROOT, "🧰️framework/🛍️products/🖥️server/📦️packages/🟦️typescript/🛣️routes-and-sockets/🟦️.ts"));

const { values } = parseArgs({ options: { base: { type: "string" }, pid: { type: "string" }, data: { type: "string" }, label: { type: "string" }, learners: { type: "string", default: "100" }, scale: { type: "string", default: "0.2" }, phases: { type: "string", default: "lecture,burst,presence" }, out: { type: "string" }, "storm-at": { type: "string" }, "presence-seconds": { type: "string", default: "30" }, "soak-seconds": { type: "string", default: "0" }, lectures: { type: "string", default: "1" }, "burst-processes": { type: "string", default: "1" }, "burst-part": { type: "string" }, epoch: { type: "string" } } });
const base = values.base!;
const pid = Number(values.pid);
const learners = Number(values.learners);
const scale = Number(values.scale);
const phases = new Set(values.phases!.split(","));
const siteDirectory = join(ROOT, "🎓️teaching/🏛️architecture/📚️course");
const courseJson = JSON.parse(readFileSync(join(siteDirectory, "🔣️.json"), "utf8")) as { id: string; quizzes: string[] };
const quizzes: string[] = courseJson.quizzes.map((path) => (JSON.parse(readFileSync(resolve(siteDirectory, path), "utf8")) as { id: string }).id);
const tenantId = courseJson.id;

const samples: { t: number; rssMiB: number; cpuS: number; db: number; wal: number; label: string }[] = [];
let label = "start";
const sampler = setInterval(async () => {
  const [rss, cpu] = await Promise.all([residentMebibytes(pid), processorSeconds(pid)]);
  const size = (name: string): number => (values.data && existsSync(join(values.data, name)) ? statSync(join(values.data, name)).size : 0);
  if (rss !== undefined && cpu !== undefined) samples.push({ t: Date.now(), rssMiB: rss, cpuS: cpu, db: size("proctor.sqlite"), wal: size("proctor.sqlite-wal"), label });
}, 500);

interface PhaseReport { name: string; seconds: number; errors: string[]; operations: ReturnType<typeof rows>; extra: Record<string, unknown>; cpuCores: number; peakRssMiB: number }
const reports: PhaseReport[] = [];
let lastInto: ReturnType<typeof measurements> | undefined;

const lag: number[] = [];
let lagDue = performance.now() + 5;
setInterval(() => { const now = performance.now(); lag.push(Math.max(0, now - lagDue)); lagDue = now + 5; }, 5);

async function phase(name: string, run: (into: ReturnType<typeof measurements>) => Promise<Record<string, unknown>>): Promise<void> {
  label = name;
  const into = measurements();
  lastInto = into;
  const startedCpu = (await processorSeconds(pid)) ?? 0;
  const started = performance.now();
  const from = samples.length;
  lag.length = 0;
  const extra = await run(into);
  const seconds = (performance.now() - started) / 1000;
  const generatorLag = { p99: percentile(lag, 99), max: percentile(lag, 100) };
  const cpu = (await processorSeconds(pid)) ?? 0;
  const peak = Math.max(0, ...samples.slice(from).map((sample) => sample.rssMiB));
  const report: PhaseReport = { name, seconds: Math.round(seconds * 10) / 10, errors: into.errors, operations: rows(into), extra: { throttled: into.throttled, requests: into.requests, generatorLagMs: generatorLag, ...extra }, cpuCores: Math.round(((cpu - startedCpu) / seconds) * 100) / 100, peakRssMiB: Math.round(peak) };
  reports.push(report);
  console.log(`\n== ${name}: ${report.seconds} s, ${into.errors.length} errors, proctor ${report.cpuCores} cores avg, peak ${report.peakRssMiB} MiB`);
  for (const row of report.operations) console.log(`  ${row.operation.padEnd(22)} n=${String(row.count).padStart(6)} p50 ${String(row.p50).padStart(7)} p95 ${String(row.p95).padStart(7)} p99 ${String(row.p99).padStart(7)} max ${String(row.max).padStart(7)}`);
  console.log(`  ${JSON.stringify(report.extra)}`);
  for (const error of into.errors.slice(0, 8)) console.log(`  ERROR ${error}`);
}

let lectureSlice: { into: ReturnType<typeof measurements>; slice: { errors: string[] } } | undefined;
for (let round = 1; phases.has("lecture") && round <= Number(values.lectures); round += 1) {
  const name = Number(values.lectures) > 1 ? `lecture ${round}` : "lecture";
  await phase(name, async () => {
    const stormAt = Number(values["storm-at"] ?? 150 * scale) * 1000;
    const dropped = pause(stormAt);
    const slice = await lecture({ role: "hall", base, tenant: tenantId, quizzes, scale, learners: Array.from({ length: learners }, (_, index) => index) }, dropped);
    const into = measurements();
    for (const [operation, list] of Object.entries(slice.latencies as Record<string, number[]>)) for (const value of list) record(into, operation, value);
    lectureSlice = { into, slice };
    return { rssAtEndMiB: Math.round((await residentMebibytes(pid)) ?? 0), sockets: slice.sockets, reconnected: slice.reconnected, resent: slice.resent, generatorLagP99: percentile(slice.lag, 99), slicedErrors: slice.errors.length, errorSample: slice.errors.slice(0, 10) };
  });
  const last = reports[reports.length - 1];
  last.operations = rows(lectureSlice!.into);
  last.errors = lectureSlice!.slice.errors;
  console.log(`\n== lecture details`);
  for (const row of last.operations) console.log(`  ${row.operation.padEnd(22)} n=${String(row.count).padStart(6)} p50 ${String(row.p50).padStart(7)} p95 ${String(row.p95).padStart(7)} p99 ${String(row.p99).padStart(7)} max ${String(row.max).padStart(7)}`);
  console.log(`  errors ${last.errors.length}; ${JSON.stringify(last.extra)}`);
}
const epoch = Number(values.epoch ?? 0);
const at = async (offsetMs: number): Promise<void> => { if (epoch > 0) await pause(Math.max(0, epoch + offsetMs - Date.now())); };
const processes = Number(values["burst-processes"]);
if (phases.has("burst") && processes > 1 && values["burst-part"] === undefined) {
  await phase("burst", async (into) => {
    const start = Date.now() + 4_000;
    const per = Math.ceil(learners / processes);
    const children = Array.from({ length: processes }, (_, part) => new Promise<Record<string, number[]>>((done, failed) => {
      const file = `${values.out ?? "burst"}.part${part}.json`;
      const child = spawn(process.execPath, [...process.execArgv, process.argv[1], "--base", base, "--pid", String(pid), "--learners", String(per), "--phases", "burst", "--burst-part", String(part), "--epoch", String(start), "--out", file, "--soak-seconds", values["soak-seconds"]!], { stdio: ["ignore", "ignore", "inherit"] });
      child.on("exit", (code) => { if (code !== 0) return failed(new Error(`burst part ${part} exited ${code}`)); done(JSON.parse(readFileSync(file, "utf8")).raw); });
    }));
    for (const raw of await Promise.all(children)) for (const [operation, list] of Object.entries(raw)) for (const value of list) record(into, operation, value);
    return { burstProcesses: processes, learners: per * processes };
  });
} else if (phases.has("burst")) {
  await phase("burst", async (into) => {
    const clients = Array.from({ length: learners }, () => {
      const learner = newId();
      return { learner, tag: learnerTag(learner), client: new ProctorClient(() => transport(base, HALL, (status: number) => (status === 429 || status === 503 ? (into.throttled += 1) : undefined)), tenantId) };
    });
    const timed = async <T>(operation: string, call: () => Promise<T>): Promise<T | undefined> => {
      const started = performance.now();
      try {
        const value = await call();
        record(into, operation, performance.now() - started);
        return value;
      } catch (error) {
        fail(into, `${operation}: ${error instanceof Error ? error.message : String(error)}`);
        return undefined;
      }
    };
    const accepted = async (operation: string, client: InstanceType<typeof ProctorClient>, command: unknown): Promise<boolean> => {
      const verdict = await timed(`burst ${operation}`, () => client.command(command));
      if (verdict !== undefined && verdict.kind !== "accepted") fail(into, `${operation}: ${verdict.kind === "rejected" ? verdict.rejection : verdict.detail}`);
      return verdict?.kind === "accepted";
    };
    const quiz = quizzes[0];
    await at(0);
    await Promise.all(clients.map(({ client, learner }) => accepted("identify-learner", client, { type: "identify-learner", id: newId(), learner, identity: { kind: "anonymous" } })));
    await Promise.all(clients.map((one, index) => timed("burst query course", () => one.client.course(one.learner))));
    await at(3_000);
    const runs = await Promise.all(clients.map(async ({ client, learner }) => {
      const run = newId();
      if (!(await accepted("start-run", client, { type: "start-run", id: newId(), learner, run, quiz, challenge: "medium", at: Date.now() }))) return undefined;
      return { run, view: await timed("burst query run", () => client.run(run, learner)) };
    }));
    await at(6_000);
    await Promise.all(clients.map(async ({ client, learner }, index) => {
      const mine = runs[index];
      if (mine?.view === undefined) return;
      for (const task of mine.view.sheet.tasks) await accepted("record-answer", client, { type: "record-answer", id: newId(), learner, run: mine.run, task: task.id, answer: answerOf(task).answer, at: Date.now() });
    }));
    await at(10_000);
    const submitStarted = performance.now();
    await Promise.all(clients.map(({ client, learner }, index) => (runs[index] === undefined ? Promise.resolve() : accepted("submit-run", client, { type: "submit-run", id: newId(), learner, run: runs[index]!.run }))));
    const submitWall = performance.now() - submitStarted;
    await at(13_000);
    const resultsStarted = performance.now();
    await Promise.all(clients.flatMap(({ client, learner }, index) => [
      timed("burst results run", () => client.run(runs[index]!.run, learner)),
      timed("burst results crowd", () => client.crowd(quiz, learner)),
      timed("burst results leaderboard", () => client.leaderboard({ period: "all-time" }, learner)),
      timed("burst results learner", () => client.learner(learner)),
    ]));
    const resultsWall = performance.now() - resultsStarted;
    const settled = await (async () => {
      const waited = performance.now();
      for (;;) {
        const board = await clients[0].client.leaderboard({ period: "all-time" }, clients[0].learner);
        if (board.learners >= learners || performance.now() - waited > 30_000) return { ranked: board.learners, projectionSettleMs: Math.round(performance.now() - waited) };
        await pause(50);
      }
    })();
    for (let round = 0; round < 5; round += 1) await Promise.all(clients.map(({ client, learner }) => timed("poll leaderboard x100", () => client.leaderboard({ period: "all-time" }, learner))));
    const soakUntil = performance.now() + Number(values["soak-seconds"]) * 1000;
    let soaked = 0;
    const soakStarted = performance.now();
    await Promise.all(clients.map(async ({ client, learner }, index) => {
      while (performance.now() < soakUntil) {
        const pick = soaked++ % 4;
        if (pick === 0) await timed("soak query run", () => client.run(runs[index]!.run, learner));
        else if (pick === 1) await timed("soak query learner", () => client.learner(learner));
        else if (pick === 2) await timed("soak query leaderboard", () => client.leaderboard({ period: "all-time" }, learner));
        else await timed("soak query crowd", () => client.crowd(quiz, learner));
      }
    }));
    const soakRate = soaked === 0 ? 0 : Math.round(soaked / ((performance.now() - soakStarted) / 1000));
    return { soakReadsPerSecond: soakRate, submitWallMs: Math.round(submitWall), resultsWallMs: Math.round(resultsWall), ...settled };
  });
}

interface Observer { count: () => number; sessions: () => number; close: () => void; ready: Promise<void>; bytes: () => number }
function observe(scope: string): Observer {
  const roster = new Map<string, unknown>();
  let bytes = 0;
  const socket = new WebSocket(presenceSocketUrl(base, scope, "observer"), { headers: forwarded(HALL), protocols: [PRESENCE_PROTOCOL] } as unknown as string[]);
  let resolveReady!: () => void;
  const ready = new Promise<void>((accept) => (resolveReady = accept));
  socket.addEventListener("message", (event) => {
    const text = typeof event.data === "string" ? event.data : "";
    bytes += text.length;
    const frame = JSON.parse(text) as { type: string; roster?: { session: string; state: unknown }[]; entries?: { session: string; state: unknown }[]; left?: string[] };
    if (frame.type === "welcome") { roster.clear(); for (const entry of frame.roster!) roster.set(entry.session, entry.state); resolveReady(); }
    if (frame.type === "batch") { for (const gone of frame.left!) roster.delete(gone); for (const entry of frame.entries!) roster.set(entry.session, entry.state); }
  });
  return { count: () => [...roster.values()].filter((state) => state !== null && state !== undefined).length, sessions: () => roster.size, close: () => socket.close(), ready, bytes: () => bytes };
}

if (phases.has("presence")) {
  await phase("presence", async (into) => {
    const scope = rosterScope(tenantId);
    const extra0: Record<string, unknown> = {};
    const observer = observe(scope);
    await observer.ready;
    const probe = new ProctorClient(() => transport(base, HALL), tenantId);
    const board = await probe.leaderboard({ period: "all-time", quiz: quizzes[0] }, undefined);
    const heavy = (index: number) => index % 20 === 0;
    const state = (tag: string, n: number, index: number) => ({ tag, identity: { kind: "anonymous" }, place: { screen: "home" }, active: true, view: { locale: "de", viewport: { x: 0, y: (n % 100) / 100 }, camera: { x: 0.5, y: 0.5 }, preferences: { theme: "dark", pets: "calm" }, ...(heavy(index) ? { board: { period: "all-time", quiz: quizzes[0] }, leaderboard: board, leaderboardAt: Date.now() } : {}) } });
    extra0.boardRows = board.rows.length;
    const members = Array.from({ length: learners }, (_, index) => ({ room: new Room(base, HALL, scope, "home", () => into), tag: learnerTag(newId()), index }));
    const joinStarted = performance.now();
    await Promise.all(members.map((member) => member.room.join()));
    for (const member of members) member.room.share(state(member.tag, 0, member.index));
    const waitFor = async (target: number, limitMs: number): Promise<number | undefined> => {
      const from = performance.now();
      while (performance.now() - from < limitMs) {
        if (observer.count() === target && observer.sessions() === target + 1) return Math.round(performance.now() - from);
        await pause(20);
      }
      return undefined;
    };
    const joined = await waitFor(learners, 20_000);
    const extra: Record<string, unknown> = { ...extra0, joinWallMs: Math.round(performance.now() - joinStarted), observerSeesAllMs: joined };
    const seconds = Number(values["presence-seconds"]);
    const pushing = (async () => {
      const until = performance.now() + seconds * 1000;
      let n = 0;
      while (performance.now() < until) {
        n += 1;
        for (const member of members) if (Math.random() < 0.3) member.room.share(state(member.tag, n, member.index));
        await pause(100);
      }
    })();
    await pushing;
    const bytesBefore = observer.bytes();
    for (let storm = 1; storm <= 2; storm += 1) {
      const started = performance.now();
      await Promise.all(members.map((member) => member.room.reconnect(0)));
      extra[`storm${storm}RejoinWallMs`] = Math.round(performance.now() - started);
      const bytesBeforeStorm = into.sockets.bytes;
      const converged = await waitFor(learners, 30_000);
      let last = -1;
      let quietSince = performance.now();
      while (performance.now() - quietSince < 1_000 && performance.now() - started < 60_000) {
        await pause(50);
        if (into.sockets.bytes !== last) { last = into.sockets.bytes; quietSince = performance.now(); }
      }
      extra[`storm${storm}DeliveredQuietAfterMs`] = Math.round(quietSince - started);
      extra[`storm${storm}DeliveredMiB`] = Math.round((into.sockets.bytes - bytesBeforeStorm) / 1048.576) / 1000;
      extra[`storm${storm}ConvergedAfterDropMs`] = converged === undefined ? "NEVER" : Math.round(performance.now() - started);
      if (converged === undefined) fail(into, `presence storm ${storm}: roster did not converge (count ${observer.count()}, sessions ${observer.sessions()})`);
    }
    extra.observerBytesPerSecondUnderPush = Math.round(bytesBefore / seconds);
    for (const member of members) member.room.leave();
    const emptied = await (async () => { const from = performance.now(); while (performance.now() - from < 15_000) { if (observer.sessions() === 1) return Math.round(performance.now() - from); await pause(50); } return undefined; })();
    extra.emptiedAfterLeaveMs = emptied ?? "NEVER";
    if (emptied === undefined) fail(into, `presence: roster kept ${observer.sessions()} sessions after everyone left`);
    observer.close();
    return extra;
  });
}

clearInterval(sampler);
const rss = samples.map((sample) => sample.rssMiB);
const growth = samples.length > 1 ? { from: samples[0].db, to: samples[samples.length - 1].db, wal: Math.max(0, ...samples.map((sample) => sample.wal)) } : undefined;
const raw = Object.fromEntries(lastInto?.latencies.entries() ?? []);
const summary = { raw: values["burst-part"] === undefined ? undefined : raw, label: values.label, learners, scale, phases: reports, rssMiB: { first: rss[0], max: Math.max(0, ...rss), last: rss[rss.length - 1] }, sqliteBytes: growth, samples: samples.filter((_, index) => index % 5 === 0) };
if (values.out) writeFileSync(values.out, JSON.stringify(summary, null, 1));
console.log(`\nrss MiB first/max/last ${rss[0]?.toFixed(0)}/${Math.max(0, ...rss).toFixed(0)}/${rss[rss.length - 1]?.toFixed(0)}; sqlite ${JSON.stringify(growth)}`);
process.exit(0);
void GIVE_UP_MS;
