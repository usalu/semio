import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import { PassThrough, Writable } from "node:stream";
import { serveWarmMcpGateway } from "../🟦️.ts";
import cases from "./staging-terminal.json" with { type: "json" };

for (const row of cases) test(`queued request receives terminal staging ${row.outcome}`, async () => {
  const input = new PassThrough(), frames: any[] = [];
  const output = new Writable({ write(chunk, _, done) { frames.push(JSON.parse(String(chunk))); done(); } });
  let settle!: () => void, entered!: () => void;
  const waiting = new Promise<void>(resolve => { settle = resolve; });
  const started = new Promise<void>(resolve => { entered = resolve; });
  const result = serveWarmMcpGateway({ input, output, cwd: process.cwd(), env: {}, args: [],
    stage: async () => { entered(); await waiting; if (row.outcome === "exception") throw Error("fixture stage failed"); return 7; },
    command: () => { throw Error("failed staging must not spawn"); },
  });
  const db = new Database(":memory:");
  try {
    await started;
    input.write(JSON.stringify({ jsonrpc: "2.0", id: 21, method: "tools/call", params: { name: "example" } }) + "\n");
    await new Promise(resolve => setImmediate(resolve));
    expect(frames).toHaveLength(0);
    settle();
    await new Promise(resolve => setImmediate(resolve));
    const oracle = db.query<{ code: number; message: string }, [string]>("select -32603 code, 'semio-os-mcp is unavailable: staging exited with status ' || case ? when 'status' then '7' else '1' end message").get(row.outcome)!;
    expect(frames).toEqual([{ jsonrpc: "2.0", id: 21, error: oracle }]);
    expect(oracle).toEqual({ code: row.code, message: row.message });
  } finally { settle(); input.end(); await result; output.destroy(); db.close(); }
});

test("client EOF aborts staging and does not start the native child", async () => {
  const input = new PassThrough(), output = new PassThrough();
  let entered!: () => void, aborted = false, spawned = false;
  const started = new Promise<void>(resolve => { entered = resolve; });
  const result = serveWarmMcpGateway({ input, output, cwd: process.cwd(), env: {}, args: [],
    stage: (_progress, signal) => new Promise(resolve => { entered(); signal.addEventListener("abort", () => { aborted = true; resolve(0); }, { once: true }); }),
    command: () => { spawned = true; return "unused"; },
  });
  await started;
  input.end();
  expect(await result).toBe(0);
  expect(aborted).toBe(true);
  expect(spawned).toBe(false);
  output.destroy();
});
