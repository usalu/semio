import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import { PassThrough } from "node:stream";
import { serveWarmMcpGateway } from "../🟦️.ts";
import cases from "./async-settlement.json" with { type: "json" };

for (const row of cases) for (const asynchronous of [false, true]) test(`${row.name} (${asynchronous ? "async" : "sync"} command)`, async () => {
  const input = new PassThrough();
  const output = new PassThrough();
  const childReady = Promise.withResolvers<{ token: unknown; pid?: number }>();
  const settlementStarted = Promise.withResolvers<void>();
  const allowSettlement = Promise.withResolvers<void>();
  const peer = `const lines = require("node:readline").createInterface({ input: process.stdin });
lines.on("line", line => { const { id } = JSON.parse(line); console.log(JSON.stringify({ jsonrpc: "2.0", id, result: {} })); });`;
  const claim = {};
  let childSignal: AbortSignal | undefined;
  let spawnedPid: number | undefined;
  let stops = 0;
  let settlements = 0;
  let exited = false;
  const served = serveWarmMcpGateway({
    stage: async (_progress, _signal, usable) => { usable(); return 0; },
    changed: () => false,
    command: () => asynchronous ? Promise.resolve(process.execPath) : process.execPath,
    args: ["--eval", peer],
    cwd: process.cwd(),
    env: process.env,
    input,
    output,
    onStop: () => { stops++; },
    onChildBegin: (_path, signal) => { childSignal = signal; return claim; },
    onChildSpawn: (_token, pid) => { spawnedPid = pid; },
    onChildProtocolReady: (token, pid) => childReady.resolve({ token, pid }),
    onChildSettled: async token => {
      expect(token).toBe(claim);
      expect(childSignal?.aborted).toBe(true);
      settlements++;
      settlementStarted.resolve();
      await allowSettlement.promise;
      if (row.reject) throw Error("fixture settlement refusal");
    },
  }).then(code => { exited = true; return code; });

  try {
    input.write(JSON.stringify({ jsonrpc: "2.0", id: 1, method: "server/discover" }) + "\n");
    const ready = await childReady.promise;
    expect(spawnedPid ?? 0).toBeGreaterThan(0);
    expect(ready).toEqual({ token: claim, pid: spawnedPid });
    input.end();
    await settlementStarted.promise;
    await new Promise<void>(resolve => setImmediate(resolve));
    expect(exited).toBe(false);
    expect(stops).toBe(1);
    allowSettlement.resolve();
    using sql = new Database(":memory:");
    const expected = sql.query("SELECT CASE WHEN ?1 THEN 1 ELSE 0 END AS exit").get(Number(row.reject));
    expect({ exit: await served }).toEqual(expected);
    expect(await served).toBe(row.exit);
    expect(settlements).toBe(1);
  } finally {
    input.end();
    allowSettlement.resolve();
    await served;
  }
});

test("queued child startup is aborted and drained before gateway exit", async () => {
  const input = new PassThrough(), output = new PassThrough();
  const entered = Promise.withResolvers<void>(), aborted = Promise.withResolvers<void>(), release = Promise.withResolvers<void>();
  let claimed = false, exited = false;
  const served = serveWarmMcpGateway({
    stage: async (_progress, _signal, usable) => { usable(); return 0; },
    changed: () => false,
    command: async signal => {
      entered.resolve();
      signal.addEventListener("abort", () => aborted.resolve(), {once:true});
      await release.promise;
      signal.throwIfAborted();
      return process.execPath;
    },
    args: [], cwd: process.cwd(), env: process.env, input, output,
    onChildBegin: () => { claimed = true; },
  }).then(code => { exited = true; return code; });
  try {
    input.write(JSON.stringify({jsonrpc:"2.0",id:1,method:"server/discover"})+"\n");
    await entered.promise;
    input.end();
    await aborted.promise;
    await new Promise<void>(resolve => setImmediate(resolve));
    expect(exited).toBe(false);
    expect(claimed).toBe(false);
    release.resolve();
    expect(await served).toBe(0);
  } finally { input.end(); release.resolve(); await served; }
});
