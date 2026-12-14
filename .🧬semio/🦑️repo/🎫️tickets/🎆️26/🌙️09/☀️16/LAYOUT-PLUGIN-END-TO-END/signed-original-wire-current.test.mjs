import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { Database } from "bun:sqlite";
import { decodeClientFrame, encodeClientFrame } from "@semio-tech/framework-replication";
import fixture from "./signed-original-wire-current.json" with { type: "json" };

const path = "🌎️hub/🧪️tests/🤝️two-client-document/🖼️layout-signed-original/🏃️scenario.ts";
const source = readFileSync(path, "utf8");
const originalCalls = source.split("\n").filter(line => line.includes("editor.socket.send(encodeClientFrame({ Original"));
assert.equal(originalCalls.length, 9);
assert.ok(originalCalls.every(line => line.endsWith(', "command"));')));
assert.match(source, /transaction: null, verb: null, line: null/u);
const db = new Database(":memory:");
try {
  assert.equal(fixture.version, 1);
  const header = db.query("SELECT printf('%02x%02x', 0, ?1) AS bytes");
  for (const { tag, frame } of fixture.cases) {
    const encoded = encodeClientFrame(frame, "command");
    assert.equal(Buffer.from(encoded.subarray(0, 2)).toString("hex"), header.get(tag).bytes);
    assert.deepEqual(decodeClientFrame(encoded), { lane: "command", frame });
  }
  console.log("signed Layout command-lane frames and trunk mutation passed");
} finally {
  db.close();
}
