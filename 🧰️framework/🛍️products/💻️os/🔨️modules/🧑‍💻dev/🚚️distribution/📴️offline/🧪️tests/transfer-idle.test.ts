import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { once } from "node:events";
import { createServer } from "node:http";
import type { AddressInfo } from "node:net";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { Script } from "node:vm";
import fixture from "./transfer-idle.json" with { type: "json" };

for (const row of fixture.scenarios) test(`verified release transfer times out after idle ${row.phase}`, { timeout: 5000 }, async () => {
  const starts = Promise.withResolvers<void>(), sentBytes = Promise.withResolvers<void>(), closed = Promise.withResolvers<void>();
  let calls = 0;
  const server = createServer((_request, response) => {
    if (++calls > 1) {
      response.end(fixture.payload);
      return;
    }
    response.on("close", closed.resolve);
    if (row.firstBytes > 0) response.write(fixture.payload.slice(0,row.firstBytes));
    starts.resolve();
  });
  server.listen(0,"127.0.0.1");
  await once(server,"listening");
  const base = `http://127.0.0.1:${(server.address() as AddressInfo).port}/`;
  const source = await readFile(new URL("../../🪣️fill/🟨️.js",import.meta.url),"utf8");
  const timers = new Map<number, () => void>(), delays: number[] = [];
  let generation = 0;
  const fill = new Script(source.replace("export async function fillReleaseV1","async function fillReleaseV1")+"\nfillReleaseV1;").runInNewContext({
    URL, Blob, Response, AbortController, Uint8Array, crypto, fetch, DOMException,
    setTimeout: (callback: () => void, delay: number) => { timers.set(++generation,callback); delays.push(delay); return generation; },
    clearTimeout: (id: number) => { timers.delete(id); },
  });
  const control = new AbortController();
  const file = {
    path:fixture.path,bytes:Buffer.byteLength(fixture.payload),sha256:createHash("sha256").update(fixture.payload).digest("hex"),
  };
  const writes: Response[] = [], flights = new Map();
  const options = {
    base,signal:control.signal,flights,
    store:{match:async()=>undefined,put:async (_:string,response:Response)=>{ writes.push(response); }},
    progress:({done}:{done:number})=>{ if(done===row.firstBytes) sentBytes.resolve(); },
  };
  const failed = fill({files:[file]},options).then(() => null, (error: Error) => error);
  try {
    await starts.promise;
    if (row.firstBytes > 0) await sentBytes.promise;
    assert.equal(timers.size,1);
    assert.deepEqual(delays,Array(row.alarms).fill(fixture.timeout));
    const deadline = [...timers.values()][0];
    assert.ok(deadline);
    deadline();
    assert.match((await failed)?.message ?? "", /^release\.transfer-idle /u);
    await closed.promise;
    assert.equal(timers.size,0);
    assert.equal(writes.length,0);
    assert.equal(flights.size,0);

    await fill({files:[file]},options);
    assert.equal(calls,2);
    assert.equal(await writes[0]?.text(),fixture.payload);
    assert.equal(timers.size,0);
  } finally {
    control.abort();
    server.closeAllConnections();
    await new Promise<void>(resolve => server.close(() => resolve()));
    await failed;
  }
});
