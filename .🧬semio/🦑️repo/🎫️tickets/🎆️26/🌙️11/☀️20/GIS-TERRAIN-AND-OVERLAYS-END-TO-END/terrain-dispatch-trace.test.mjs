import assert from "node:assert/strict";
import { test } from "node:test";
import { instrumentTerrainDispatch } from "./terrain-dispatch-trace.mjs";

test("chunk dispatch instrumentation preserves arguments, await ordering and failure", async () => {
  const source = 'async function run(importAction, pages, dispatchOne, importChunkArguments) { for (const page of pages) { await dispatchOne(importAction, { ...importChunkArguments(page) }); } } return run;';
  const instrumented = instrumentTerrainDispatch(source, "chunks");
  assert(instrumented.matched);
  const trace = [], original = [], globalThis = { __terrainTraceChunk: (...args) => trace.push(args) };
  const run = Function("globalThis", instrumented.body)(globalThis);
  await run("importElevationGridFile", [{ chunk: 0, chunkCount: 2, payload: "abc" }, { chunk: 1, chunkCount: 2, payload: "de" }], async (action, args) => original.push([action, args]), page => page);
  assert.deepEqual(original.map(row => row[1].payload), ["abc", "de"]);
  assert.deepEqual(trace, [["dispatch-start", 0, 2, 3], ["dispatch-end", 0, 2, 3], ["dispatch-start", 1, 2, 2], ["dispatch-end", 1, 2, 2]]);
  const error = Error("dispatch failed");
  await assert.rejects(run("importElevationGridFile", [{ chunk: 0, chunkCount: 2, payload: "x" }], async () => { throw error; }, page => page), caught => caught === error);
  assert.deepEqual(trace.at(-1), ["dispatch-start", 0, 2, 1]);
  assert.equal(instrumentTerrainDispatch("unrelated", "chunks").matched, false);
});

test("controller tracing records command receipt only on a completed channel", async () => {
  const source = 'async function run(actionId, wire, hopTrace, client, hopDetail, dispatch) { let frames; frames = await hopTrace.timeAsync("channel", hopDetail, () => client.command(wire.command, wire.view, dispatch)); return frames; } return run;';
  const instrumented = instrumentTerrainDispatch(source, "command");
  assert(instrumented.matched);
  const trace = [], run = Function("globalThis", instrumented.body)({ __terrainTraceChunk: (...args) => trace.push(args) });
  assert.equal(await run("importElevationGridFile", { command: new Uint8Array(7), view: null }, { timeAsync: (_label, _detail, fn) => fn() }, { command: async () => [1, 2] }, {}, null).then(result => result.length), 2);
  assert.deepEqual(trace, [["command-start", null, null, 7], ["command-end", null, null, 2]]);
});

test("completion observation preserves results and isolates observer failure", () => {
  const source = "function run(frames, outcome) { const ordinary = []; return ordinary.length; } return run;";
  const instrumented = instrumentTerrainDispatch(source, "outcome");
  assert(instrumented.matched);
  const events = [];
  const run = Function("globalThis", instrumented.body)({ __terrainTraceFrame: (...args) => events.push(args) });
  assert.equal(run([{ Invocation: { in_reply_to: 7 } }, { OperationCompleted: { operation: 9, revision: 3, history_patch: [1], ui_scope: [] } }], { instanceId: 4 }), 0);
  assert.deepEqual(events, [["outcome", 4, { Invocation: { in_reply_to: 7 } }], ["outcome", 4, { OperationCompleted: { operation: 9, revision: 3, history_patch: [1], ui_scope: [] } }]]);
  assert.equal(Function("globalThis", instrumented.body)({ __terrainTraceFrame: () => { throw Error("observer"); } })([{}], { instanceId: 4 }), 0);
});

test("adapter observes completion without altering it", () => {
  const source = "function run(channel, completion) { channel.onOperationCompleted((completion) => { channel.consume(completion); }); } return run;";
  const instrumented = instrumentTerrainDispatch(source, "completion");
  assert(instrumented.matched);
  const events = [], consumed = [];
  Function("globalThis", instrumented.body)({ __terrainTraceCompletion: (...args) => events.push(args) })({ onOperationCompleted: cb => cb({ operation: 8 }), consume: value => consumed.push(value) }, null);
  assert.deepEqual(events, [[{ operation: 8 }]]);
  assert.deepEqual(consumed, [{ operation: 8 }]);
});

test("command reply observer receives exact frames and decoder without changing results", async () => {
  const source = 'async function run(actionId, wire, hopTrace, client, hopDetail, dispatch, decodePackValue) { let frames; frames = await hopTrace.timeAsync("channel", hopDetail, () => client.command(wire.command, wire.view, dispatch)); return frames; } return run;';
  const instrumented = instrumentTerrainDispatch(source, "command"), seen = [], frames = [{ Invocation: { in_reply_to: 76 } }], decode = () => null;
  const run = Function("globalThis", instrumented.body)({ __terrainTraceCommand: (...args) => seen.push(args) });
  assert.equal(await run("importElevationGridFile", { command: new Uint8Array(2) }, { timeAsync: (_a, _b, fn) => fn() }, { command: async () => frames }, {}, null, decode), frames);
  assert.deepEqual(seen, [[frames, decode]]);
});
