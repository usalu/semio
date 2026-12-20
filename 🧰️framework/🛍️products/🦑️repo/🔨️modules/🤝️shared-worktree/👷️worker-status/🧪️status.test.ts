import {expect, test} from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import {appendFileSync, chmodSync, mkdirSync, mkdtempSync, readFileSync, rmSync, statSync, writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {meshGateV1} from "../🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs";
import {filterActivityV1, projectActivityV1, readJournalTailV1, readTranscriptV1, readWorkerStatusV1, serveWorkerStatusV1, workerStatusPolicyV1, workerStatusRequestErrorV1, workerStatusRequestV1} from "./🟨️status.mjs";
import activityFixture from "./🧪️activity.json";
import statusFixture from "./🧪️status.json";
import serviceSchema from "./🧬️service.json";
import statusSchema from "./🧬️status.json";
import topologySchema from "./🧬️topology.json";
import transcriptSchema from "./🧬️transcript.json";
import accountsSchema from "./🧬️accounts.json";

const ajv = () => new Ajv2020({allErrors: true});
const validateStatus = ajv().compile(statusSchema);
const service = ajv().addSchema(serviceSchema, "service");
const validateRequest = service.getSchema("service#/$defs/request")!;
const validateResponse = service.getSchema("service#/$defs/response")!;
const validateIdentity = service.getSchema("service#/$defs/identity")!;
const quiet = () => {};
const sleep = (ms: number) => new Promise(done => setTimeout(done, ms));

const workspace = () => {
  const root = mkdtempSync(join(tmpdir(), "worker-status-"));
  const socketFolder = mkdtempSync("/tmp/sws-");
  const worktree = join(root, "worktree"), mesh = join(root, "mesh");
  mkdirSync(join(worktree, ".cache", "f", "boot"), {recursive: true});
  mkdirSync(join(worktree, ".cache", "f", "sidecars"), {recursive: true});
  mkdirSync(mesh, {recursive: true});
  writeFileSync(join(mesh, "origin.json"), JSON.stringify({version: 1, originId: "g1-test"}));
  return {root, worktree, mesh, socket: join(socketFolder, "s.sock"), environment: {...process.env, SEMIO_WORKER_STATUS_DIR: join(root, "service")},
    dispose: () => {rmSync(root, {force: true, recursive: true}); rmSync(socketFolder, {force: true, recursive: true});}};
};

test("the shared projection reproduces the language-agnostic activity fixture of the Windows client", () => {
  const rows = projectActivityV1(activityFixture.starts, activityFixture.completed, (pid: number) => activityFixture.livePids.includes(pid));
  expect(rows.map(row => row.state as string)).toEqual(activityFixture.expected);
  expect(rows.every(row => validateStatus({...statusFixture.snapshot, activity: [row]}))).toBe(true);
});

test("the status fixture is valid, its rows and transcript bytes match their expectations", () => {
  expect(validateStatus(statusFixture.snapshot)).toBe(true);
  expect(ajv().compile(transcriptSchema)(statusFixture.transcript)).toBe(true);
  expect(statusFixture.snapshot.activity.map(row => row.state)).toEqual(statusFixture.expected.states);
  expect(statusFixture.snapshot.activity.filter(row => row.state === "running")).toHaveLength(statusFixture.expected.running);
  expect(Buffer.byteLength(statusFixture.transcript.stdout, "utf8")).toBe(statusFixture.expected.stdoutBytes);
});

test("journal tails skip a cut first line, partial writes and broken lines, and dedupe a retried outcome", () => {
  const space = workspace();
  try {
    const file = join(space.mesh, "gate.jsonl");
    const row = (index: number) => JSON.stringify({id: index.toString(16).padStart(32, "0"), atMs: 1000 + index, peer: "g1-m02", verb: "ping", ok: true});
    writeFileSync(file, `${Array.from({length: 200}, (_, index) => row(index + 1)).join("\n")}\n${row(200)}\nnot json\n{"atMs":`);
    const tail = readJournalTailV1(file, 5000);
    expect(tail.length).toBeGreaterThan(10);
    expect(tail.length).toBeLessThan(80);
    const rows = projectActivityV1([], readJournalTailV1(file), () => false);
    expect(rows).toHaveLength(200);
    expect(rows[0]).toMatchObject({atMs: 1200, state: "succeeded"});
    expect(readJournalTailV1(join(space.mesh, "missing.jsonl"))).toEqual([]);
    expect(projectActivityV1([{version: 1, id: "f".repeat(32), atMs: 5000, pid: process.pid, peer: "g1-m03", verb: "status"}], [], () => true)[0]!.state).toBe("running");
    expect(projectActivityV1([{version: 1, id: "f".repeat(32), atMs: 5000, pid: 999999, peer: "g1-m03", verb: "status"}], [], () => false)[0]!.state).toBe("interrupted");
  } finally {space.dispose();}
});

test("gate commands become schema-valid status rows with owner-only byte-exact transcripts, and filters find them by outcome and output", async () => {
  const space = workspace();
  try {
    const ping = await meshGateV1("g1-m02", "ping", space.mesh);
    const refused = await meshGateV1("g1-m03", "rm -rf /", space.mesh);
    const now = Date.now();
    writeFileSync(join(space.worktree, ".cache", "f", "boot", "beat.json"), JSON.stringify({wallMs: now - 1000}));
    writeFileSync(join(space.worktree, ".cache", "f", "sidecars", "build-agent.json"), JSON.stringify({wallMs: now - 60000}));
    const status = readWorkerStatusV1({worktree: space.worktree, meshDirectory: space.mesh, nowMs: now});
    expect(validateStatus(status)).toBe(true);
    expect(status).toMatchObject({origin: "g1-test", total: 2, active: 0, components: {replica: {state: "running"}, buildAgent: {state: "stopped"}, mesh: {state: "missing", port: 22977}}});
    expect(status.activity.map(row => row.state).sort()).toEqual(["refused", "succeeded"]);
    const succeeded = status.activity.find(row => row.state === "succeeded")!;
    const record = readTranscriptV1(space.mesh, succeeded.id)!;
    expect(record.stdout).toBe(`${JSON.stringify(ping.answer)}\n`);
    expect(record.exitCode).toBe(0);
    expect(succeeded).toMatchObject({exitCode: 0, capture: "present", durationMs: record.durationMs});
    expect(readTranscriptV1(space.mesh, status.activity.find(row => row.state === "refused")!.id)!.stdout).toBe(`${JSON.stringify(refused.answer)}\n`);
    expect(statSync(join(space.mesh, "gate-transcripts")).mode & 0o777).toBe(0o700);
    expect(statSync(join(space.mesh, "gate-transcripts", `${succeeded.id}.json`)).mode & 0o777).toBe(0o600);
    const lookup = (id: string) => readTranscriptV1(space.mesh, id);
    expect(filterActivityV1(status.activity, {state: "refused"}, lookup)).toHaveLength(1);
    expect(filterActivityV1(status.activity, {text: "g1-test"}, lookup).map(row => row.verb)).toEqual(["ping"]);
    expect(filterActivityV1(status.activity, {text: "gate.refused"}, lookup).map(row => row.state)).toEqual(["refused"]);
    expect(filterActivityV1(status.activity, {sinceMs: now + 1}, lookup)).toHaveLength(0);
    expect(readTranscriptV1(space.mesh, "../../etc/passwd")).toBeNull();
    chmodSync(join(space.mesh, "gate-transcripts"), 0o000);
    expect(readTranscriptV1(space.mesh, succeeded.id)).toBeNull();
    chmodSync(join(space.mesh, "gate-transcripts"), 0o700);
  } finally {space.dispose();}
});

test("requests are validated by the shared rules and by the schema alike", () => {
  const cases: unknown[] = [{op: "status"}, {op: "watch", limit: 10, filter: {state: "failed", text: "x"}}, {op: "transcript", id: "a".repeat(32), purpose: "export"},
    {op: "transcript", id: "a".repeat(32)}, {op: "shell"}, {op: "status", limit: -1}, {op: "status", filter: {owner: "x"}}, {op: "status", extra: 1}, {op: "machines"}, {op: "storage"}, {op: "clear-plan", target: "dependency-generations"}, {op: "clear", target: "build-outputs"}, {op: "clear"}, {op: "clear", target: "Bad Target"}, {op: "status", target: "x"}, {op: "clear", target: "plugin-outputs", scope: "🌊️flow"}, {op: "clear", target: "plugin-outputs", scope: "../etc"}, {op: "clear", target: "plugin-outputs", scope: ""}, {op: "accounts"}, {op: "account-reveal", target: "codex-cli"}, {op: "account-reveal"}, {op: "account-reveal", target: "shell"}, [], null];
  for (const request of cases) expect(workerStatusRequestErrorV1(request) === undefined).toBe(validateRequest(request) as boolean);
});

test("the service answers identity, status, transcript and topology, audits reads, refuses bad lines, cancels a closed watch and drains", async () => {
  const space = workspace();
  const controller = new AbortController();
  try {
    await meshGateV1("g1-m02", "ping", space.mesh);
    const served = serveWorkerStatusV1({socket: space.socket, worktree: space.worktree, meshDirectory: space.mesh, environment: space.environment, signal: controller.signal, log: quiet});
    let identity: any;
    for (let tries = 0; tries < 50 && identity === undefined; tries++) {try {[identity] = await workerStatusRequestV1(space.socket, {op: "identity"});} catch {await sleep(50);}}
    expect(validateResponse(identity)).toBe(true);
    expect(validateIdentity(identity.value)).toBe(true);
    expect(identity.value).toMatchObject({pid: process.pid, origin: "g1-test", client: {state: "none"}, draining: false});
    expect(statSync(space.socket).mode & 0o777).toBe(0o600);
    expect(await serveWorkerStatusV1({socket: space.socket, worktree: space.worktree, meshDirectory: space.mesh, environment: space.environment, log: quiet})).toBe(0);
    const [status] = await workerStatusRequestV1(space.socket, {op: "status", limit: 10});
    expect(validateResponse(status) && validateStatus(status.value)).toBe(true);
    const [transcript] = await workerStatusRequestV1(space.socket, {op: "transcript", id: status.value.activity[0].id, purpose: "export"});
    expect(ajv().compile(transcriptSchema)(transcript.value)).toBe(true);
    const [missing] = await workerStatusRequestV1(space.socket, {op: "transcript", id: "0".repeat(32), purpose: "view"});
    expect(missing).toMatchObject({ok: false, error: {key: "status.transcript-missing"}});
    expect(readFileSync(join(space.root, "service", "access.jsonl"), "utf8").trimEnd().split("\n").map(line => JSON.parse(line))).toEqual([
      expect.objectContaining({op: "transcript", purpose: "export", found: true}), expect.objectContaining({purpose: "view", found: false})]);
    const [bad] = await workerStatusRequestV1(space.socket, {op: "shell"});
    expect(bad).toMatchObject({ok: false, error: {key: "status.bad-request"}});
    expect(validateResponse(bad)).toBe(true);
    const [topology] = await workerStatusRequestV1(space.socket, {op: "topology"});
    expect(ajv().compile(topologySchema)(topology.value)).toBe(true);
    expect(topology.value).toMatchObject({storeAvailable: false, workers: []});
    const address = /[^\s@"]+@[^\s@"]+/u;
    const [accounts] = await workerStatusRequestV1(space.socket, {op: "accounts"}, {timeoutMs: 60000});
    expect(validateResponse(accounts) && ajv().compile(accountsSchema)(accounts.value.accounts)).toBe(true);
    expect(accounts.value.accounts.origin).toBe("g1-test");
    expect(accounts.value.catalog.map((row: {id: string}) => row.id)).toEqual(accountsSchema.$defs.id.enum);
    expect(address.test(JSON.stringify(accounts))).toBe(false);
    const [reveal] = await workerStatusRequestV1(space.socket, {op: "account-reveal", target: "codex-cli"}, {timeoutMs: 60000});
    expect(reveal.ok === true && Object.keys(reveal.value).join() === "id,email" && reveal.value.id === "codex-cli").toBe(true);
    const audit = readFileSync(join(space.root, "service", "access.jsonl"), "utf8");
    expect(JSON.parse(audit.trimEnd().split("\n").pop()!)).toMatchObject({op: "account-reveal", target: "codex-cli"});
    expect(address.test(audit)).toBe(false);
    const watching = new AbortController();
    const seen: any[] = [];
    const watched = workerStatusRequestV1(space.socket, {op: "watch"}, {signal: watching.signal, stop: line => {seen.push(line); return false;}}).catch(error => error.code);
    for (let tries = 0; tries < 40 && seen.length === 0; tries++) await sleep(50);
    await meshGateV1("g1-m03", "ping", space.mesh);
    for (let tries = 0; tries < 60 && !seen.some(line => line.value.total === 2); tries++) await sleep(50);
    expect(seen.some(line => line.value.total === 2)).toBe(true);
    watching.abort();
    expect(await watched).toBe("ABORT_ERR");
    const [drained] = await workerStatusRequestV1(space.socket, {op: "drain"});
    expect(drained.value.draining).toBe(true);
    expect(await served).toBe(0);
    await expect(workerStatusRequestV1(space.socket, {op: "identity"}, {timeoutMs: 500})).rejects.toBeDefined();
  } finally {controller.abort(); space.dispose();}
});

test("the client is restarted with back-off after a failure, stays closed after a quit, and stops with the service", async () => {
  const space = workspace();
  const controller = new AbortController();
  try {
    const client = join(space.root, "client.sh"), runs = join(space.root, "runs");
    writeFileSync(client, `#!/bin/sh\necho run >> "${runs}"\n[ "$(wc -l < "${runs}")" -ge 3 ] && exit 0\nexit 9\n`);
    chmodSync(client, 0o755);
    const served = serveWorkerStatusV1({socket: space.socket, worktree: space.worktree, meshDirectory: space.mesh, environment: space.environment, signal: controller.signal, log: quiet, client, graphical: () => true,
      policy: {...workerStatusPolicyV1, backoffMs: 20, backoffMaximumMs: 40}});
    let identity: any;
    for (let tries = 0; tries < 100 && identity?.value.client.state !== "quit"; tries++) {await sleep(50); try {[identity] = await workerStatusRequestV1(space.socket, {op: "identity"});} catch {}}
    expect(identity.value.client).toEqual({state: "quit", pid: null, restarts: 2});
    expect(readFileSync(runs, "utf8").trim().split("\n")).toHaveLength(3);
    controller.abort();
    expect(await served).toBe(0);
    const headless = new AbortController();
    const second = serveWorkerStatusV1({socket: space.socket, worktree: space.worktree, meshDirectory: space.mesh, environment: space.environment, signal: headless.signal, log: quiet, client, graphical: () => false});
    let state: any;
    for (let tries = 0; tries < 50 && state === undefined; tries++) {try {[state] = await workerStatusRequestV1(space.socket, {op: "identity"});} catch {await sleep(50);}}
    expect(state.value.client.state).toBe("headless");
    headless.abort();
    expect(await second).toBe(0);
    const absent = new AbortController();
    const third = serveWorkerStatusV1({socket: space.socket, worktree: space.worktree, meshDirectory: space.mesh, environment: space.environment, signal: absent.signal, log: quiet, client: join(space.root, "none"), graphical: () => true});
    let missing: any;
    for (let tries = 0; tries < 50 && missing === undefined; tries++) {try {[missing] = await workerStatusRequestV1(space.socket, {op: "identity"});} catch {await sleep(50);}}
    expect(missing.value.client.state).toBe("missing");
    absent.abort();
    expect(await third).toBe(0);
  } finally {controller.abort(); space.dispose();}
});

test("a status read keeps working without a store and with an unreadable journal", () => {
  const space = workspace();
  try {
    appendFileSync(join(space.mesh, "gate.jsonl"), "");
    chmodSync(join(space.mesh, "gate.jsonl"), 0o000);
    const status = readWorkerStatusV1({worktree: join(space.root, "absent"), meshDirectory: space.mesh, nowMs: 5000});
    expect(validateStatus(status)).toBe(true);
    expect(status).toMatchObject({total: 0, components: {replica: {state: "missing"}, buildAgent: {state: "missing"}, mesh: {state: "missing"}}});
  } finally {space.dispose();}
});
