const assert = require("node:assert/strict");
const fs = require("node:fs");
const ts = require("typescript");
const [path, fixture] = process.argv.slice(2);
const tree = ts.createSourceFile(path, fs.readFileSync(path, "utf8"), ts.ScriptTarget.Latest, true);
const worker = tree.statements.find(node => ts.isFunctionDeclaration(node) && node.name?.text === "streamAssetResponse");
const source = ts.transpileModule(worker.getText(tree), {compilerOptions: {target: ts.ScriptTarget.ES2022}}).outputText;
async function check(scenario) {
  const events = [];
  let reads = 0;
  let current = true;
  const page = new Uint8Array([5, 6]);
  const cancel = name => {
    events.push(name);
    return Promise.resolve();
  };
  const reader = {
    read: async () => {
      if (scenario.phase === "reader") current = false;
      if (reads++ > 0) return {done: true};
      return {done: false, value: page};
    },
    cancel: () => cancel("reader-cancelled"),
    releaseLock: () => events.push("reader-released"),
  };
  let finishCancellation;
  const realBody = scenario.phase === "reader-real" ? new ReadableStream({
    type: "bytes",
    pull(controller) {
      const request = controller.byobRequest;
      request.view[0] = 5;
      request.respond(1);
      current = false;
    },
    cancel() {
      events.push("reader-cancelled");
      return new Promise(resolve => {finishCancellation = resolve;});
    },
  }) : undefined;
  const response = {
    ok: true, status: 200,
    headers: new Headers({"content-length": String(scenario.phase === "bounds" ? 9 : 2)}),
    body: realBody ?? {getReader: () => reader, cancel: () => cancel("body-cancelled")},
  };
  const ports = {
    fetch: async () => {
      if (scenario.phase === "headers") current = false;
      return response;
    },
    ownedStep: (_label, run) => run(),
    monitoredSuspension: (_label, run) => run(),
    browserAssetNetworkStep: run => run(),
    ASSET_RESPONSE_BYTE_CAPACITY: 8, ASSET_RESPONSE_PAGE_BYTES: 4, ASSET_SEAL_ATTEMPTS: 1,
    runtime: {reserveAssetResponse: () => true, pushAssetResponsePage: () => events.push("page-admitted")},
    macrotask: async () => {},
  };
  const stream = new Function(...Object.keys(ports), source + "\nreturn streamAssetResponse;")(...Object.values(ports));
  let error;
  let received;
  try {
    const attempt = stream("https://example.invalid/reference", scenario.phase === "retained", new AbortController().signal, () => {
      if (!current) throw new DOMException("retired generation", "AbortError");
    });
    const result = attempt.catch(error => error);
    if (realBody) {
      await new Promise(resolve => setImmediate(resolve));
      assert.equal(realBody.locked, true);
      assert.equal(typeof finishCancellation, "function");
      finishCancellation();
    }
    const failure = await result;
    if (failure instanceof Error) throw failure;
    received = failure;
  } catch (failure) { error = failure.name; }
  if (realBody && !realBody.locked) events.push("reader-released");
  assert.equal(error ?? null, scenario.error, scenario.phase);
  if (scenario.phase === "retained") assert.equal(received[0], page);
  assert.deepEqual(events, scenario.events, scenario.phase);
  console.log(scenario.phase, JSON.stringify(events));
}
(async () => {for (const scenario of JSON.parse(fs.readFileSync(fixture, "utf8"))) await check(scenario);})().catch(error => {console.error(error); process.exitCode = 1;});
