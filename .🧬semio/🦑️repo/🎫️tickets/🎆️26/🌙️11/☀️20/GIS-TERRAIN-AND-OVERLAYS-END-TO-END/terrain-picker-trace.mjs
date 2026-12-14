export function installTerrainPickerTrace() {
  const tracked = new WeakSet(), seen = new WeakSet(), attached = new WeakSet(), trace = { selected: 0, selectedSizes: [], events: [] }, limit = 32;
  globalThis.__terrainPickerTrace = trace;
  const dispatch = [];
  globalThis.__terrainDispatchTrace = dispatch;
  let active = null;
  globalThis.__terrainTraceChunk = (kind, index, count, size) => { if (kind === "dispatch-start") active = { index, count }; if (dispatch.length < limit) dispatch.push({ kind, index, count, size }); };
  const id = value => typeof value === "string" && /^(0|[1-9][0-9]{0,19})$/u.test(value) && BigInt(value) <= 0xffffffffffffffffn ? value : null;
  globalThis.__terrainTraceCommand = (replies, decode) => {
    if (dispatch.length >= limit) return;
    const summaries = replies.slice(0, 8).map(frame => {
      const kind = Object.keys(frame)[0], value = frame[kind] ?? {};
      if (kind !== "Invocation") return { kind, reply: typeof value.in_reply_to === "number" ? value.in_reply_to : null };
      let output = "absent", operationId = null, generation = null;
      if (value.output?.length) {
        try { const decoded = decode(new Uint8Array(value.output)); operationId = id(decoded?.operationId); generation = id(decoded?.generation); output = operationId !== null && generation !== null ? "operation" : decoded === null ? "null" : Array.isArray(decoded) ? "array" : typeof decoded; } catch { output = "undecodable"; }
      }
      return { kind, reply: typeof value.in_reply_to === "number" ? value.in_reply_to : null, output, operationId, generation, diagnostics: value.diagnostics?.length ?? 0, mutations: value.mutations?.length ?? 0, history: !!value.history_patch?.length, ui: !!value.ui_scope?.length };
    });
    dispatch.push({ kind: "command-reply", index: active?.index ?? null, count: active?.count ?? null, frames: summaries });
  };
  const frames = [];
  globalThis.__terrainCompletionTrace = frames;
  const scalar = value => typeof value === "bigint" && value >= 0n && value <= 0xffffffffffffffffn ? value.toString() : typeof value === "number" || typeof value === "string" && value.length <= 96 ? value : null;
  const append = value => { if (frames.length >= 128) frames.shift(); frames.push(value); };
  globalThis.__terrainTraceFrame = (phase, instance, frame) => {
    const kind = Object.keys(frame)[0], value = frame[kind] ?? {};
    append({ phase, kind, instance: scalar(instance), reply: scalar(value.in_reply_to), operation: scalar(value.operation), revision: scalar(value.revision), history: !!value.history_patch?.length, ui: !!value.ui_scope?.length });
  };
  globalThis.__terrainTraceCompletion = value => append({ phase: "adapted", instance: scalar(value.instanceId), operation: scalar(value.operation), revision: scalar(value.revision), history: value.historyPatch != null, ui: value.uiScope != null });
  const record = (kind, size) => { if (trace.events.length < limit) trace.events.push({ kind, size }); };
  const observe = (event, all) => {
    if (!(event.target instanceof HTMLInputElement) || !event.target.files) return;
    for (const file of event.target.files) {
      if ((!all && file.size !== 65536) || seen.has(file)) continue;
      seen.add(file);
      if (trace.selectedSizes.length < limit) trace.selectedSizes.push(file.size);
      if (file.size === 65536) { tracked.add(file); trace.selected = Math.min(trace.selected + 1, limit); }
    }
  };
  const click = HTMLInputElement.prototype.click;
  HTMLInputElement.prototype.click = function (...args) {
    try { if (this.type === "file" && this.accept === ".asc" && !attached.has(this)) { attached.add(this); this.addEventListener("change", event => observe(event, true), { capture: true, once: true }); } } catch {}
    return click.apply(this, args);
  };
  document.addEventListener("change", event => observe(event, false), true);
  const slice = Blob.prototype.slice;
  Blob.prototype.slice = function (...args) {
    const result = slice.apply(this, args);
    if (tracked.has(this)) { tracked.add(result); record("slice", result.size); }
    return result;
  };
  const arrayBuffer = Blob.prototype.arrayBuffer;
  Blob.prototype.arrayBuffer = function (...args) {
    const result = arrayBuffer.apply(this, args);
    if (tracked.has(this)) { record("arrayBuffer", this.size); void result.then(value => record("arrayBufferDone", value.byteLength), () => record("arrayBufferError", 0)); }
    return result;
  };
  const read = FileReader.prototype.readAsArrayBuffer;
  FileReader.prototype.readAsArrayBuffer = function (blob) {
    if (tracked.has(blob)) { record("fileReader", blob.size); this.addEventListener("loadend", () => record(this.error ? "fileReaderError" : "fileReaderDone", this.result instanceof ArrayBuffer ? this.result.byteLength : 0), { once: true }); }
    return read.call(this, blob);
  };
}
