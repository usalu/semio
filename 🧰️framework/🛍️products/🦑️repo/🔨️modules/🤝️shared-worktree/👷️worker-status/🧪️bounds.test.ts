/** 🧪️ Law test of the memory bounds of the worker status service (2026-12-19, `🧬️service.json#/$defs/bounds`): the pure rules equal the independent Python oracle and the stored expectation case by case; a watch client that stops reading is closed with a bounded backlog instead of queueing a snapshot per refresh; many watch ticks retain nothing; a service above its resident budget drains and ends with the recycle exit code and a service below it keeps running.
 * @see ./🧪️bounds.py
 * @see ./🧪️bounds.json */
import {expect, test} from "bun:test";
import {appendFileSync, copyFileSync, mkdirSync, mkdtempSync, rmSync, writeFileSync} from "node:fs";
import {createConnection} from "node:net";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {readTopologyV1} from "../🗺️topology/🟦️.ts";
import {renderWorkerStatusAgentV1} from "./🍎️macos/🟦️.ts";
import {decideResidentV1, decideWatchBacklogV1, serveWorkerStatusV1, workerStatusDirectoryV1, workerStatusPolicyV1, workerStatusRequestV1, workerStatusSocketV1} from "./🟨️status.mjs";
import {runWorkerStatusScriptV1} from "./📜️script.ts";
import service from "./🧬️service.json";
import cases from "./🧪️bounds.json";

const bounds = service.$defs.bounds.const;
const oracle = (() => {
  const done = Bun.spawnSync([testPythonV1() ?? Bun.which("python3") ?? "python3", "-I", fileURLToPath(new URL("./🧪️bounds.py", import.meta.url)), "--run", fileURLToPath(new URL("./🧪️bounds.json", import.meta.url))]);
  if (done.exitCode !== 0) throw Error(done.stderr.toString());
  return JSON.parse(done.stdout.toString()) as readonly unknown[];
})();
const sleep = (ms: number) => new Promise(done => setTimeout(done, ms));
const run = (entry: (typeof cases.cases)[number]) => entry.kind === "resident" ? decideResidentV1(workerStatusPolicyV1, (entry.input as {megabytes: number}).megabytes) : decideWatchBacklogV1(workerStatusPolicyV1, entry.input as {backlogBytes: number; stalledSinceMs: number; nowMs: number});

const workspace = (rows: number) => {
  const root = mkdtempSync(join(tmpdir(), "worker-status-bounds-")), socketFolder = mkdtempSync("/tmp/swb-");
  const worktree = join(root, "worktree"), mesh = join(root, "mesh");
  mkdirSync(join(worktree, ".cache", "f", "boot"), {recursive: true});
  mkdirSync(mesh, {recursive: true});
  writeFileSync(join(mesh, "origin.json"), JSON.stringify({version: 1, originId: "g1-test"}));
  const at = Date.now() - 100000;
  writeFileSync(join(mesh, "gate.jsonl"), Array.from({length: rows}, (_, index) => JSON.stringify({atMs: at + index, peer: "g1-m01", verb: "ping", ok: true, id: index.toString(16).padStart(32, "0"), durationMs: 5, exitCode: 0, capture: "present"})).join("\n") + "\n");
  return {root, worktree, mesh, socket: join(socketFolder, "s.sock"), environment: {...process.env, SEMIO_WORKER_STATUS_DIR: join(root, "service")}, dispose: () => {rmSync(root, {force: true, recursive: true}); rmSync(socketFolder, {force: true, recursive: true});}};
};
const start = async (space: ReturnType<typeof workspace>, policy: Record<string, unknown>, extra: Record<string, unknown> = {}) => {
  const controller = new AbortController(), lines: {key: string; en: string; de: string}[] = [];
  const served = serveWorkerStatusV1({socket: space.socket, worktree: space.worktree, meshDirectory: space.mesh, environment: space.environment, signal: controller.signal, log: notice => {lines.push(notice);}, policy: {...workerStatusPolicyV1, ...policy} as never, ...extra});
  for (let tries = 0; tries < 100; tries++) {try {await workerStatusRequestV1(space.socket, {op: "identity"}); break;} catch {await sleep(30);}}
  return {controller, lines, served};
};

test("the bounds are declared in the schema and read by the service from there", () => {
  expect(Object.keys(bounds).sort()).toEqual(["recycleExitCode", "residentBudgetMegabytes", "residentCheckMilliseconds", "watchBacklogBytes", "watchMinimumIntervalMilliseconds", "watchStalledMilliseconds"]);
  for (const [key, value] of Object.entries(bounds)) expect((workerStatusPolicyV1 as Record<string, unknown>)[key]).toBe(value);
  expect(bounds.residentBudgetMegabytes).toBeLessThanOrEqual(1024);
  expect(bounds.recycleExitCode).not.toBe(0);
});

test("the rules equal the independent oracle and the stored expectation, case by case", () => {
  cases.cases.forEach((entry, index) => {
    expect(run(entry), entry.name).toEqual(oracle[index] as never);
    expect(oracle[index], `stored expectation of ${entry.name}`).toEqual(entry.expect as never);
  });
});

test("a watch client that stops reading is closed after the stall deadline and never holds more than the backlog bound plus one snapshot", async () => {
  const space = workspace(3000), limit = 262144;
  const {controller, lines, served} = await start(space, {watchMs: 20, watchBacklogBytes: limit, watchStalledMilliseconds: 600, watchMinimumIntervalMilliseconds: 10});
  try {
    const [status] = await workerStatusRequestV1(space.socket, {op: "status", limit: 5000});
    const snapshot = JSON.stringify(status).length;
    expect(snapshot).toBeGreaterThan(300000);
    const connection = createConnection(space.socket);
    let received = 0, closed = false;
    connection.on("connect", () => {connection.write(`${JSON.stringify({op: "watch"})}\n`); connection.pause();});
    connection.on("data", chunk => {received += chunk.length;});
    connection.on("close", () => {closed = true;});
    connection.on("error", () => {});
    await sleep(2500);
    expect(lines.some(line => line.key === "status.watch-stalled")).toBe(true);
    connection.resume();
    for (let tries = 0; tries < 100 && !closed; tries++) await sleep(30);
    expect(closed).toBe(true);
    const kernel = 4 * 1048576;
    expect(received).toBeLessThanOrEqual(limit + 3 * snapshot + kernel);
    expect(received).toBeLessThan(2500 / 20 * snapshot / 4);
  } finally {controller.abort(); await served; space.dispose();}
});

test("many watch ticks of a reading client retain nothing in the service", async () => {
  const space = workspace(2000);
  const {controller, served} = await start(space, {watchMs: 10, watchMinimumIntervalMilliseconds: 10});
  try {
    const connection = createConnection(space.socket);
    let received = 0;
    connection.on("connect", () => connection.write(`${JSON.stringify({op: "watch"})}\n`));
    connection.on("data", chunk => {received += chunk.length;});
    connection.on("error", () => {});
    await sleep(500);
    Bun.gc(true);
    const before = process.memoryUsage();
    for (let round = 0; round < 6; round++) {
      appendFileSync(join(space.mesh, "gate.jsonl"), `${JSON.stringify({atMs: Date.now(), peer: "g1-m02", verb: "ping", ok: true, id: "", durationMs: 1, exitCode: 0})}\n`);
      await sleep(400);
    }
    Bun.gc(true);
    await sleep(100);
    Bun.gc(true);
    const after = process.memoryUsage();
    connection.destroy();
    expect(received).toBeGreaterThan(5 * 200000);
    expect(after.heapUsed - before.heapUsed).toBeLessThan(48 * 1048576);
    expect(after.external - before.external).toBeLessThan(48 * 1048576);
    expect(after.arrayBuffers - before.arrayBuffers).toBeLessThan(48 * 1048576);
  } finally {controller.abort(); await served; space.dispose();}
});

test("journal changes cause at most one snapshot per minimum interval and connection", async () => {
  const space = workspace(5), interval = 300;
  const {controller, served} = await start(space, {watchMs: 60000, watchMinimumIntervalMilliseconds: interval});
  try {
    let lines = 0;
    const connection = createConnection(space.socket);
    connection.on("connect", () => connection.write(`${JSON.stringify({op: "watch"})}\n`));
    connection.on("data", chunk => {lines += chunk.toString("utf8").split("\n").length - 1;});
    connection.on("error", () => {});
    await sleep(300);
    const before = lines;
    for (let round = 0; round < 40; round++) {appendFileSync(join(space.mesh, "gate.jsonl"), `${JSON.stringify({atMs: Date.now() + round, peer: "g1-m02", verb: "ping", ok: true, id: "", durationMs: 1, exitCode: 0})}\n`); await sleep(15);}
    await sleep(interval + 200);
    connection.destroy();
    expect(lines - before).toBeGreaterThanOrEqual(1);
    expect(lines - before).toBeLessThanOrEqual(Math.ceil(800 / interval) + 2);
  } finally {controller.abort(); await served; space.dispose();}
});

test("a service above its resident budget drains and ends with the recycle exit code, in English and German, and leaves no socket", async () => {
  const space = workspace(3);
  let megabytes = 100;
  const {lines, served} = await start(space, {residentCheckMilliseconds: 20, drainMs: 500}, {resident: () => megabytes});
  await sleep(150);
  const [identity] = await workerStatusRequestV1(space.socket, {op: "identity"});
  expect(identity.ok).toBe(true);
  megabytes = 9367;
  const code = await served;
  expect(code).toBe(bounds.recycleExitCode);
  const notice = lines.find(line => line.key === "status.recycling")!;
  expect(notice.en).toContain("9367 MB");
  expect(notice.de).toContain("9367 MB");
  expect(notice.de).toContain("Budget");
  await expect(workerStatusRequestV1(space.socket, {op: "identity"}, {timeoutMs: 300})).rejects.toBeDefined();
  space.dispose();
});

test("a service at or below its budget keeps running until it is stopped, and ends with 0", async () => {
  const space = workspace(3);
  const {controller, lines, served} = await start(space, {residentCheckMilliseconds: 20}, {resident: () => bounds.residentBudgetMegabytes});
  await sleep(300);
  expect(lines.some(line => line.key === "status.recycling")).toBe(false);
  controller.abort();
  expect(await served).toBe(0);
  space.dispose();
});

test("the script serves on the socket of its environment and returns the exit code of the service", async () => {
  const space = workspace(3), controller = new AbortController();
  const environment = {...space.environment, SEMIO_WORKSPACE_ROOT: space.worktree, SEMIO_FLEET_MESH_DIR: space.mesh, SEMIO_WORKER_STATUS_SOCKET: space.socket};
  const done = runWorkerStatusScriptV1(["serve"], controller.signal, () => {}, () => {}, environment);
  for (let tries = 0; tries < 100; tries++) {try {await workerStatusRequestV1(space.socket, {op: "identity"}); break;} catch {await sleep(30);}}
  const [answer] = await workerStatusRequestV1(space.socket, {op: "drain"});
  expect(answer.ok).toBe(true);
  expect(await done).toBe(0);
  space.dispose();
});

test("the environment the installer writes into the agent makes the service bind the socket the installer and its probe use, and it logs its start first", async () => {
  const home = mkdtempSync("/tmp/swh-"), worktree = join(home, "Documents", "semio");
  const plist = renderWorkerStatusAgentV1(readTopologyV1(), "g1", {home, user: "worker", worktree, language: "en"});
  const block = /<key>EnvironmentVariables<\/key><dict>(.*?)<\/dict>/su.exec(plist)![1]!;
  const written = Object.fromEntries([...block.matchAll(/<key>([^<]+)<\/key><string>([^<]*)<\/string>/gu)].map(match => [match[1]!, match[2]!]));
  expect(written.SEMIO_WORKER_STATUS_SOCKET).toBeUndefined();
  expect(written.SEMIO_WORKER_STATUS_DIR).toBeUndefined();
  const environment = {HOME: home, ...written, SEMIO_WORKSPACE_ROOT: join(home, "missing-worktree")} as Record<string, string>;
  const expected = join(home, "Library", "Application Support", "semio", "fleet", "worker-status", "status.sock");
  expect(workerStatusSocketV1(environment)).toBe(expected);
  expect(workerStatusDirectoryV1(environment)).toBe(join(home, "Library", "Application Support", "semio", "fleet", "worker-status"));
  const controller = new AbortController(), lines: string[] = [];
  const served = serveWorkerStatusV1({environment, worktree: environment.SEMIO_WORKSPACE_ROOT!, signal: controller.signal, log: notice => {lines.push(notice.key);}});
  try {
    let identity: any;
    for (let tries = 0; tries < 100 && identity === undefined; tries++) {try {[identity] = await workerStatusRequestV1(workerStatusSocketV1(environment), {op: "identity"}, {timeoutMs: 1500});} catch {await sleep(30);}}
    expect(identity.value).toMatchObject({pid: process.pid, socket: expected, draining: false});
    expect(lines.slice(0, 2)).toEqual(["status.starting", "status.listening"]);
  } finally {controller.abort(); await served; rmSync(home, {recursive: true, force: true});}
});
