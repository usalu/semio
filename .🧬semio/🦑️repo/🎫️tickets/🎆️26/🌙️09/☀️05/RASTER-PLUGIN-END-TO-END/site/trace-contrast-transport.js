(() => {
  const trace = window.__contrastTransportTrace = { phase: "", events: [] };
  const names = /patchLayers|contrast|gesture|typing|command|effect|uiPatch/iu;
  const workers = new WeakSet();
  const post = Worker.prototype.postMessage;
  const log = (direction, value) => {
    if (!trace.phase || trace.events.length >= 100) return;
    const keys = typeof value === "object" && value !== null ? Object.keys(value).slice(0, 12) : [];
    const detail = Object.fromEntries(keys.flatMap(key => {
      const field = value[key];
      if (typeof field === "string" && (field.length <= 60 || names.test(field.slice(0, 400)))) return [[key, field.slice(0, 120)]];
      if (typeof field === "number" || typeof field === "boolean") return [[key, field]];
      if (ArrayBuffer.isView(field) || field instanceof ArrayBuffer) {
        const source = ArrayBuffer.isView(field) ? new Uint8Array(field.buffer, field.byteOffset, Math.min(256, field.byteLength)) : new Uint8Array(field, 0, Math.min(256, field.byteLength));
        return [[key, { bytes: field.byteLength, head: new TextDecoder().decode(source).match(names)?.[0] }]];
      }
      return [];
    }));
    trace.events.push({ phase: trace.phase, direction, keys, detail });
  };
  Worker.prototype.postMessage = function(...args) {
    if (!workers.has(this)) {
      workers.add(this);
      this.addEventListener("message", event => log("in", event.data));
    }
    log("out", args[0]);
    return Reflect.apply(post, this, args);
  };
  for (const kind of ["input", "change", "focusout"]) addEventListener(kind, event => {
    if (event.target instanceof HTMLInputElement && event.target.id.endsWith(".contrast.input")) log(kind, { value: event.target.value, trusted: event.isTrusted });
  }, { capture: true });
})();
