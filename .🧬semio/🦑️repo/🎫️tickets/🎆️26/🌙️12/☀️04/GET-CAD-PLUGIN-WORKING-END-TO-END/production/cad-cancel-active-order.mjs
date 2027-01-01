/** 🛑 Observes trusted cancellation while the selected file still has an unread slice. */
import assert from "node:assert/strict";

export function assertActiveCancelOrder(trace) {
  const held = trace.indexOf("held");
  const click = trace.indexOf("trusted-cancel");
  const abort = trace.indexOf("reader-abort");
  const detached = trace.indexOf("detached");
  assert.ok(held >= 0 && held < click && click < abort && abort < detached, "Expected reader-abort after trusted Cancel and before task detachment");
  assert.ok(!trace.includes("read-released"), "The held read must remain pending until cancellation settles");
}

export function installActiveCancelReadProbe({ name, bytes }) {
  const slice = Blob.prototype.slice;
  const read = FileReader.prototype.readAsArrayBuffer;
  const abort = FileReader.prototype.abort;
  const heldSlices = new WeakSet();
  const trace = [];
  let targetReader;
  let task;
  const probe = window.__cadActiveCancel = {
    trace,
    watchTask(row) { task = row; },
  };
  Blob.prototype.slice = function(start, end, type) {
    const part = slice.call(this, start, end, type);
    if (this instanceof File && this.name === name && this.size === bytes && start === 256 * 1024 && end === bytes) heldSlices.add(part);
    return part;
  };
  FileReader.prototype.readAsArrayBuffer = function(part) {
    if (!heldSlices.has(part) || targetReader) return read.call(this, part);
    targetReader = this;
    trace.push("held");
  };
  FileReader.prototype.abort = function() {
    const result = abort.call(this);
    if (this === targetReader) trace.push(task?.isConnected ? "reader-abort" : "reader-abort-after-detach");
    return result;
  };
  window.addEventListener("click", event => {
    if (event.isTrusted && task?.contains(event.target) && event.target.closest("[data-semio-task-manager-cancel]")) {
      probe.trace.push("trusted-cancel");
    }
  }, { capture: true });
}
