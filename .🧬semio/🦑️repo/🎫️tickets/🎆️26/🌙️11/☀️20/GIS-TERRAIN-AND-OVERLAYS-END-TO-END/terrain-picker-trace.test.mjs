import assert from "node:assert/strict";
import { test } from "node:test";
import { runInNewContext } from "node:vm";
import { installTerrainPickerTrace } from "./terrain-picker-trace.mjs";

test("picker trace observes only the chosen maximum file and preserves read results", async () => {
  let onChange;
  class Blob { constructor(size) { this.size = size; } slice(start, end) { return new Blob(end - start); } arrayBuffer() { return Promise.resolve(new ArrayBuffer(this.size)); } }
  class File extends Blob {}
  class FileReader { addEventListener(_type, callback) { this.callback = callback; } readAsArrayBuffer(blob) { this.result = new ArrayBuffer(blob.size); this.callback?.(); return undefined; } }
  class HTMLInputElement { constructor(files) { this.files = files; } click() {} }
  const document = { addEventListener: (_name, callback) => { onChange = callback; } }, context = { Blob, File, FileReader, HTMLInputElement, document, WeakSet, ArrayBuffer };
  runInNewContext(`(${installTerrainPickerTrace.toString()})()`, context);
  const unrelated = new File(20), selected = new File(65536);
  onChange({ target: new HTMLInputElement([unrelated, selected]) });
  await unrelated.slice(0, 10).arrayBuffer();
  const slice = selected.slice(0, 32768), promise = slice.arrayBuffer();
  assert.equal((await promise).byteLength, 32768);
  const reader = new FileReader(); assert.equal(reader.readAsArrayBuffer(slice), undefined);
  assert.deepEqual(JSON.parse(JSON.stringify(context.__terrainPickerTrace)), { selected: 1, selectedSizes: [65536], events: [{ kind: "slice", size: 32768 }, { kind: "arrayBuffer", size: 32768 }, { kind: "arrayBufferDone", size: 32768 }, { kind: "fileReader", size: 32768 }, { kind: "fileReaderDone", size: 32768 }] });
});

test("trace listener failure cannot block the native chooser", () => {
  class Blob { slice() {} arrayBuffer() {} }
  class FileReader { readAsArrayBuffer() {} }
  class HTMLInputElement { constructor() { this.type = "file"; this.accept = ".asc"; } addEventListener() { throw Error("instrumentation failed"); } click(value) { return value; } }
  const context = { Blob, FileReader, HTMLInputElement, document: { addEventListener() {} }, WeakSet, ArrayBuffer };
  runInNewContext(`(${installTerrainPickerTrace.toString()})()`, context);
  assert.equal(new HTMLInputElement().click("native-result"), "native-result");
});

test("detached owned picker reports selected sizes and traces only the maximum file", async () => {
  class Blob { constructor(size) { this.size = size; } slice(start, end) { return new Blob(end - start); } arrayBuffer() { return Promise.resolve(new ArrayBuffer(this.size)); } }
  class File extends Blob {}
  class FileReader { readAsArrayBuffer() {} }
  class HTMLInputElement { constructor(files) { this.files = files; this.type = "file"; this.accept = ".asc"; } addEventListener(_type, callback) { this.change = callback; } click(value) { assert(this.change, "listener exists before native click"); this.clicked = value; return "native-result"; } }
  const context = { Blob, File, FileReader, HTMLInputElement, document: { addEventListener() {} }, WeakSet, ArrayBuffer };
  runInNewContext(`(${installTerrainPickerTrace.toString()})()`, context);
  const input = new HTMLInputElement([new File(17), new File(65536)]);
  assert.equal(input.click("argument"), "native-result");
  assert.equal(input.clicked, "argument");
  input.change({ target: input });
  await input.files[1].slice(0, 65536).arrayBuffer();
  assert.deepEqual(JSON.parse(JSON.stringify(context.__terrainPickerTrace)), { selected: 1, selectedSizes: [17, 65536], events: [{ kind: "slice", size: 65536 }, { kind: "arrayBuffer", size: 65536 }, { kind: "arrayBufferDone", size: 65536 }] });
});

test("completion trace records only bounded metadata", () => {
  class Blob { slice() {} arrayBuffer() {} }
  class FileReader { readAsArrayBuffer() {} }
  class HTMLInputElement { click() {} }
  const context = { Blob, FileReader, HTMLInputElement, document: { addEventListener() {} }, WeakSet, ArrayBuffer };
  runInNewContext(`(${installTerrainPickerTrace.toString()})()`, context);
  context.__terrainTraceFrame("outcome", 4, { OperationCompleted: { operation: 9n, revision: 3n, history_patch: [99], ui_scope: [], secret: "private" } });
  context.__terrainTraceCompletion({ instanceId: 4, operation: 9, revision: 3, historyPatch: {}, uiScope: null, secret: "private" });
  assert.deepEqual(JSON.parse(JSON.stringify(context.__terrainCompletionTrace)), [{ phase: "outcome", kind: "OperationCompleted", instance: 4, reply: null, operation: "9", revision: "3", history: true, ui: false }, { phase: "adapted", instance: 4, operation: 9, revision: 3, history: true, ui: false }]);
  for (let i = 0; i < 140; i++) context.__terrainTraceFrame("outcome", 4, { Ack: {} });
  assert.equal(context.__terrainCompletionTrace.length, 128);
});

test("command replies retain chunk correlation and only safe output shape", () => {
  class Blob { slice() {} arrayBuffer() {} } class FileReader { readAsArrayBuffer() {} } class HTMLInputElement { click() {} }
  const context = { Blob, FileReader, HTMLInputElement, document: { addEventListener() {} }, WeakSet, ArrayBuffer, Uint8Array };
  runInNewContext(`(${installTerrainPickerTrace.toString()})()`, context);
  context.__terrainTraceChunk("dispatch-start", 1, 2, 32768);
  context.__terrainTraceCommand([{ Invocation: { in_reply_to: 76, output: [1], diagnostics: [], mutations: [], history_patch: [1], ui_scope: [] } }], () => ({ operationId: "123", generation: "4", payload: "private" }));
  const row = JSON.parse(JSON.stringify(context.__terrainDispatchTrace)).at(-1);
  assert.deepEqual(row, { kind: "command-reply", index: 1, count: 2, frames: [{ kind: "Invocation", reply: 76, output: "operation", operationId: "123", generation: "4", diagnostics: 0, mutations: 0, history: true, ui: false }] });
  assert(!JSON.stringify(row).includes("private"));
});
