const assert = require("node:assert/strict");
const fs = require("node:fs");
const { EventEmitter } = require("node:events");
const fixture = JSON.parse(fs.readFileSync(process.argv[2], "utf8"));
const bus = new EventEmitter(); let pending = false, current = null, a = 0, b = 0;
const callbacks = {a: () => a++, b: () => b++};
for (const step of fixture.steps) {
  if (step.op === "request") { if (!pending) { pending = true; bus.emit("wake"); } }
  else if (step.op.startsWith("install-")) { if (current) bus.off("wake", callbacks[current]); current = step.op.at(-1); bus.on("wake", callbacks[current]); if (pending) bus.emit("wake"); }
  else if (step.op === "take") { assert.equal(pending,true); pending = false; }
  else if (step.op.startsWith("drop-") && current === step.op.at(-1)) { bus.off("wake", callbacks[current]); current = null; }
  assert.deepEqual({a,b,pending},{a:step.a,b:step.b,pending:step.pending});
}
process.stdout.write("EventEmitter raster wake oracle passed\n");

const retryBus = new EventEmitter(); let immediate = 0, retries = 0, workPending = false, retryPending = false;
for (const step of fixture.retry_steps) {
  if (step.op === "install") { retryBus.on("immediate", () => immediate++); retryBus.on("retry", () => retries++); }
  else if (step.op === "retry" && !workPending && !retryPending) { retryPending = true; retryBus.emit("retry"); }
  else if (step.op === "request") { retryPending = false; if (!workPending) { workPending = true; retryBus.emit("immediate"); } }
  else if (step.op === "take") { assert.equal(workPending,true); workPending=false; }
  else if (step.op === "take-retry") { assert.equal(retryPending,true); retryPending=false; }
  assert.deepEqual({immediate,retry:retries,pending:workPending,retry_pending:retryPending}, {immediate:step.immediate,retry:step.retry,pending:step.pending,retry_pending:step.retry_pending});
}
process.stdout.write("EventEmitter retry oracle passed\n");
