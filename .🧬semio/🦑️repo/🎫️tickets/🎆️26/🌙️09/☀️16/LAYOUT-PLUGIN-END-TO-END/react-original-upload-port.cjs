const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const Module = require("node:module");
const ts = require("typescript");
const root = process.cwd();
const kernel = path.join(root, "🧰️framework/🔨️modules");
const shell = process.argv[2];
const wireFile = path.join(kernel, "🛰️backbone/🧱️worker-wire/🟦️.ts");
const priorLoad = Module._load;
Module._load = function (request, parent, isMain) {
  if (request === "@semio-tech/framework/backbone") return priorLoad(wireFile, parent, isMain);
  if (parent?.filename === wireFile && !/packs/.test(request)) return {};
  if (request.startsWith(".") && request.endsWith("/🟦️")) {
    const file = path.resolve(path.dirname(parent.filename), request + ".ts");
    if (fs.existsSync(file)) return priorLoad(file, parent, isMain);
  }
  return priorLoad(request, parent, isMain);
};
require.extensions[".ts"] = (module, filename) => {
  const result = ts.transpileModule(fs.readFileSync(filename, "utf8"), {
    fileName: filename, reportDiagnostics: true, compilerOptions: { module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ESNext }
  });
  assert.equal(result.diagnostics.length, 0, filename);
  module._compile(result.outputText, filename);
};
const { encodeBackboneWorkerResponse, decodeBackboneWorkerRequest } = require(wireFile);
const { ShellOriginalUploads, encodeUploadReceipt, documentOriginalUploadEffect } = require(path.resolve(shell, "🧵️backbone-worker/📤️original-upload/🟦️.ts"));
const canonical = JSON.parse(fs.readFileSync(path.join(kernel, "🎠️kernel/📦️document-original-upload/🔣️.json"), "utf8"));
const scope = { spaceId: "space-layout", documentId: "doc-layout", clientInstanceId: "layout-owner" };
const hex = value => Buffer.from(value).toString("hex");
const ownerOf = value => Number(new DataView(value.buffer, value.byteOffset).getBigUint64(1, true));
const receipt = (status, data) => ({ kind: "original-upload-reply", ...scope, operationId: "sample", ...data, status });
assert.deepEqual([null, receipt("opened"), receipt("accepted", { nextOffset: 16384 }),
  receipt("committed", { length: 4, hash: Array(32).fill(17) }), receipt("closed"), receipt("failed")]
  .map(reply => hex(encodeUploadReceipt(7, reply))), canonical.valid);
assert.deepEqual(documentOriginalUploadEffect({ documentOriginalUploadPage: { req: 2, owner: 7, offset: 0, bytes: [1, 2] } }),
  { kind: "page", req: 2, owner: 7, offset: 0, bytes: [1, 2] });

class FakeWorker extends EventTarget {
  requests = [];
  postMessage(message) { this.requests.push(decodeBackboneWorkerRequest(message.wire)); }
  reply(value) { this.dispatchEvent(new MessageEvent("message", { data: { wire: encodeBackboneWorkerResponse(value) } })); }
}

(async () => {
  const port = new ShellOriginalUploads();
  const worker = new FakeWorker();
  const otherWorker = new FakeWorker();
  let current = true;
  const pending = port.open(worker, scope, 4, "image/png", () => current);
  assert.equal(pending[0], 0);
  const owner = ownerOf(pending);
  const operationId = worker.requests[0].operationId;
  assert.equal(worker.requests[0].kind, "original-upload-open");
  assert.equal(hex(port.open(worker, scope, 4, "image/png", () => true)), "0506");
  assert.equal(hex(port.step(otherWorker, scope, owner, { kind: "commit" })), "0505");
  assert.equal(hex(port.step(worker, { ...scope, clientInstanceId: "other-owner" }, owner, { kind: "commit" })), "0505");
  worker.reply(receipt("opened", { operationId: "foreign-request" }));
  assert.equal(hex(port.step(worker, scope, owner, { kind: "commit" })), "0506");
  const ready = port.poll(worker, scope, owner);
  worker.reply(receipt("opened", { operationId }));
  assert.equal((await ready)[0], 1);
  port.step(worker, scope, owner, { kind: "page", offset: 0, bytes: [1, 2, 3, 4] });
  assert.deepEqual(worker.requests.at(-1).bytes, [1, 2, 3, 4]);
  const accepted = port.poll(worker, scope, owner);
  worker.reply(receipt("accepted", { operationId, nextOffset: 4 }));
  assert.equal((await accepted)[0], 2);
  port.step(worker, scope, owner, { kind: "commit" });
  worker.reply(receipt("committed", { operationId, length: 4, hash: Array(32).fill(17) }));
  assert.equal((await port.poll(worker, scope, owner))[0], 3);
  assert.equal(hex(await port.poll(worker, scope, owner)), "0505");
  assert.equal(worker.requests.at(-1).kind, "original-upload-commit");
  const victim = ownerOf(port.open(worker, scope, 4, "image/png", () => current));
  const retiring = port.poll(worker, scope, victim);
  current = false;
  worker.reply(receipt("opened", { operationId: worker.requests.at(-1).operationId }));
  assert.equal(hex(await retiring), "0505");
  assert.equal(worker.requests.at(-1).kind, "original-upload-cancel");
  port.dispose();
  console.log("React upload port, real Pack worker framing, neutral binary receipts, ownership, paging, commit and retirement passed.");
})().catch(error => { console.error(error); process.exitCode = 1; });