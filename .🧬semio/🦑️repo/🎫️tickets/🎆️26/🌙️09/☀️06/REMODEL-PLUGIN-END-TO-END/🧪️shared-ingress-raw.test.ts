import { expect, test } from "bun:test";
import { resolve } from "node:path";
const { createShardCommandIngressPages } = await import(resolve("🧰️framework/🔨️modules/🎭️actor/📮️shard-client/📜️wire/🟦️.ts"));
const route = { owner: 7n, generation: 11n, commandIndex: 1, commandCount: 3, instance: 13, seq: 17n };

test("only the received raw bytes and cursor cross the actor command boundary", () => {
  const command = Uint8Array.from({ length: 4101 }, (_, index) => index & 0xff);
  const pages = createShardCommandIngressPages({ ...route, command });
  const expected = Buffer.from(command);
  command.fill(3);
  expect(pages.map(page => Object.keys(page))).toEqual([["cursor", "bytes"], ["cursor", "bytes"]]);
  expect(Buffer.compare(Buffer.concat(pages.map(page => page.bytes)), expected)).toBe(0);
});

test("records split construction time for the existing Load archive route", () => {
  const command = new Uint8Array(1024 * 1024);
  command[0] = 32;
  const samples = [];
  for (let turn = 0; turn < 7; turn++) {
    const start = performance.now();
    const pages = createShardCommandIngressPages({ ...route, command });
    samples.push(performance.now()-start);
    expect(pages.length).toBe(256);
  }
  samples.sort((a,b) => a-b);
  console.log("median ms:", samples[3]);
});
