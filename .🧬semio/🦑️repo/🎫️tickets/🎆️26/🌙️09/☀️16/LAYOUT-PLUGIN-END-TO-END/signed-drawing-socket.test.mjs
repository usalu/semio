import assert from "node:assert/strict";
import { documentSocket, persistedDocumentBatch } from "./signed-drawing-socket.mjs";
const a = {}, b = {};
const hello = { SocketHelloV1: {} };
const welcome = id => ({ Welcome: { server_frontier: { document_id: id } } });
const sent = [{ socket: a, frame: hello }];
assert.equal(documentSocket(sent, [{ socket: b, frame: welcome("doc") }], "doc"), null);
assert.equal(documentSocket(sent, [{ socket: a, frame: welcome("other") }], "doc"), null);
assert.equal(documentSocket(sent, [{ socket: a, frame: welcome("doc") }], "doc"), a);
console.log("Signed Drawing socket cases passed");

const batch = { Commands: { batch_id: 17, envelopes: [{ document_id: "doc", mutation_id: "edit" }] } };
const ack = { Ack: { batch_id: 17, stages: ["Persisted", { Applied: { outcome: "Accepted" } }], frontier: { document_id: "doc", head_edit_id: "edit", last_commit_seq: 4 } } };
assert.equal(persistedDocumentBatch([{socket:a,frame:batch}], [{socket:b,frame:ack}], a, "doc"), null);
assert.equal(persistedDocumentBatch([{socket:a,frame:batch}], [{socket:a,frame:{Ack:{...ack.Ack,batch_id:18}}}], a, "doc"), null);
assert.equal(persistedDocumentBatch([{socket:a,frame:batch}], [{socket:a,frame:{Ack:{...ack.Ack,frontier:{...ack.Ack.frontier,document_id:"other"}}}}], a, "doc"), null);
assert.equal(persistedDocumentBatch([{socket:a,frame:batch}], [{socket:a,frame:ack}], a, "doc")?.batch_id, 17);
