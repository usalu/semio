import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import { PassThrough, Writable } from "node:stream";
import { serveWarmMcpGateway } from "../🟦️.ts";
import cases from "./warm-readiness.json" with { type: "json" };

for (const row of cases) test(`warm readiness for ${row.method} with flush ${row.flush}`, async () => {
  const input = new PassThrough();
  const frames: string[] = [];
  const delivered: string[] = [];
  let written: (() => void) | undefined;
  const output = new Writable({ write(frame, _, callback) {
    const text = String(frame);
    frames.push(text);
    written = () => { delivered.push(text); callback(); };
  } });
  const result = serveWarmMcpGateway({ input, output, cwd: process.cwd(), env: {}, args: [],
    stage: (_progress, signal) => new Promise(resolve => signal.addEventListener("abort", () => resolve(0), { once: true })),
    command: () => { throw Error("warm readiness must not launch a child"); },
  });
  const flush = () => { const callback = written; written = undefined; callback?.(); };
  const sql = new Database(":memory:");
  try {
    input.write(JSON.stringify({ jsonrpc: "2.0", method: row.method, id: 1 })+"\n");
    await new Promise(resolve => setImmediate(resolve));
    expect(delivered).toHaveLength(0);
    if (row.flush) flush();
    await new Promise(resolve => setImmediate(resolve));
    const oracle = sql.query<{ reply: number; ready: number }, [string, number]>(`SELECT
      ?1 IN ('initialize', 'ping') AS reply,
      ?1 = 'initialize' AND ?2 AS ready`).get(row.method, Number(row.flush))!;
    expect(frames).toHaveLength(oracle.reply);
    for (const frame of frames.map(text => JSON.parse(text))) {
      expect(frame.jsonrpc).toBe("2.0");
      expect(frame.id).toBe(1);
      if (row.method === "initialize") expect(frame.result.serverInfo.name).toBe("semio");
      else expect(frame.result).toEqual({});
    }
    const ready = delivered.some(text => JSON.parse(text).result?.serverInfo?.name === "semio");
    expect(ready).toBe(Boolean(oracle.ready));
    expect(ready).toBe(row.ready);
  } finally {
    input.end();
    await result;
    flush();
    output.destroy();
    sql.close();
  }
});
