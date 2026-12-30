/** 🧪 Exact archive operation IDs compared with the shared wire fixture and an independent BigInt LEB128 reader. */
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
import { resolve } from "node:path";

const root = process.cwd();
const path = "🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🧪️tests/🧫️fixtures/🗃️archive-operation/🔣️.json";
const law = JSON.parse(await readFile(path, "utf8"));
const command = await import(pathToFileURL(resolve(root, "🧰️framework/🔨️modules/🧾️app-channel/🎛️command-codec/🟦️.ts")));
const frame = await import(pathToFileURL(resolve(root, "🧰️framework/🔨️modules/🧾️app-channel/🎞️frame-codec/🟦️.ts")));
const host = await import(pathToFileURL(resolve(root, "🧰️framework/🔨️modules/🧾️app-channel/🗃️archive-load-host/🟦️.ts")));
const hex = value => new Uint8Array(Buffer.from(value, "hex"));
const independent = bytes => { let value = 0n, shift = 0n; for (const byte of bytes) { value |= BigInt(byte & 127) << shift; if (!(byte & 128)) return value; shift += 7n; } throw Error("truncated"); };

test("archive operation u64 round-trips exactly", () => {
  const operation = BigInt(law.operation);
  for (const row of law.commands) {
    const expected = hex(row.hex), input = { [row.kind]: { seq: law.sequence, operation } };
    assert.equal(independent(expected.subarray(2)), operation);
    assert.deepEqual(command.encodeAppCommand(input), expected);
    assert.deepEqual(command.decodeAppCommand(expected), input);
  }
  const expected = hex(law.readyFrameHex), input = { DocumentArchiveLoad: { in_reply_to: law.sequence, status: { operation, state: "ready", completed: 1, total: 1, ahead: 0, fault: [] } } };
  assert.deepEqual(frame.encodeAppFrame(input), expected);
  assert.deepEqual(frame.decodeAppFrame(expected), input);
  const driver = host.DocumentArchiveLoadHost.admitted(operation);
  const step = driver.step(() => law.sequence);
  assert.deepEqual(step.command.PollDocumentArchiveLoad, { seq: law.sequence, operation });
  assert.equal(driver.answer(law.sequence, input).kind, "status");
  assert.deepEqual(driver.step(() => law.sequence + 1).command.AcknowledgeDocumentArchiveLoad, { seq: law.sequence + 1, operation });
});
