import { test } from "node:test";
import assert from "node:assert/strict";
import { packageOriginalRead } from "./socket.mjs";
import { safeSignedJourneyFailureV1, closeSignedJourneyBrowserV1 } from "./diagnostics.mjs";

test("Package custody cannot borrow earlier or unclosed traffic with a reused id", () => {
  const socket = {}, original = Buffer.from([1, 2, 3]), hash = Buffer.alloc(32, 7), address = "blake3:" + hash.toString("hex");
  const entry = (sequence, kind, value) => ({ socket, sequence, frame: { [kind]: value } });
  const open = { request_id: 1, link_id: "link", frontier: { document_id: "doc" } };
  const opened = { request_id: 1, length: 3, hash }, page = { request_id: 1, offset: 0, bytes: original }, closed = { request_id: 1 };
  const outbound = [entry(0, "OriginalOpen", open), entry(2, "OriginalRead", { request_id: 1, offset: 0, length: 3 })];
  const inbound = [entry(1, "OriginalOpened", opened), entry(3, "OriginalPage", page), entry(4, "OriginalClosed", closed)];
  const anchors = { outbound: outbound.length, inbound: inbound.length }, source = { linkId: "link", documentId: "doc", original, address };
  outbound.push(entry(5, "OriginalOpen", open));
  assert.equal(packageOriginalRead(outbound, inbound, anchors, source), null);
  inbound.push(entry(6, "OriginalOpened", opened));
  outbound.push(entry(7, "OriginalRead", { request_id: 1, offset: 0, length: 3 }));
  inbound.push(entry(8, "OriginalPage", page), entry(9, "OriginalClosed", closed));
  assert.deepEqual(packageOriginalRead(outbound, inbound, anchors, source), { requestId: 1, pages: 1, passes: 1 });
  assert.throws(() => packageOriginalRead(outbound, inbound, { ...anchors, inbound: 2 }, source), /prior matching read closed/);
  outbound.push(entry(10, "OriginalOpen", open));
  assert.throws(() => packageOriginalRead(outbound, inbound, anchors, source), /unique/);
});

test("bounded stage diagnostics preserve the primary failure", async () => {
  const secret = "private-source-identity", underlying = new Error(secret);
  assert.equal(safeSignedJourneyFailureV1(underlying, false, "png").message, "Signed Layout browser journey failed at png");
  const untrusted = safeSignedJourneyFailureV1(underlying, false, secret);
  assert.equal(untrusted.message, "Signed Layout browser journey failed");
  assert.ok(!untrusted.stack.includes(secret));
  await closeSignedJourneyBrowserV1(Promise.reject(underlying), true);
  await assert.rejects(closeSignedJourneyBrowserV1(Promise.reject(underlying)), /Signed Layout browser close failed/);
});
