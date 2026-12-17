import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import { PassThrough } from "node:stream";
import { serveWarmMcpGateway } from "../🟦️.ts";
import cases from "./async-settlement.json" with { type: "json" };

for (const row of cases) test(row.name, async () => {
  const input = new PassThrough();
  const output = new PassThrough();
  const childReady = Promise.withResolvers<void>();
  const settlementStarted = Promise.withResolvers<void>();
  const allowSettlement = Promise.withResolvers<void>();
  const peer = `const lines = require("node:readline").createInterface({ input: process.stdin });
lines.on("line", line => { const { id } = JSON.parse(line); console.log(JSON.stringify({ jsonrpc: "2.0", id, result: {} })); });`;
  const claim = {};
  let stops = 0;
  let settlements = 0;
  let exited = false;
  const served = serveWarmMcpGateway({
    stage: async (_progress, _signal, usable) => { usable(); return 0; },
    changed: () => false,
    command: () => process.execPath,
    args: ["--eval", peer],
    cwd: process.cwd(),
    env: process.env,
    input,
    output,
    onStop: () => { stops++; },
    onChildBegin: () => claim,
    onChildProtocolReady: () => childReady.resolve(),
    onChildSettled: async token => {
      expect(token).toBe(claim);
      settlements++;
      settlementStarted.resolve();
      await allowSettlement.promise;
      if (row.reject) throw Error("fixture settlement refusal");
    },
  }).then(code => { exited = true; return code; });

  try {
    input.write(JSON.stringify({ jsonrpc: "2.0", id: 1, method: "server/discover" }) + "\n");
    await childReady.promise;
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
