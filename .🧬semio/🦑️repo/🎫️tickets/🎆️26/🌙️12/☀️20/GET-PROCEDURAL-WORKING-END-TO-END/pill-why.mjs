/** 🕵️ Page probe for who halts an evaluation: every pointer and key event with its target, and every message naming flowEvalCancel or halted, with the sender's stack; read `window.__why`. */
export const why = () => {
  const started = performance.now();
  const at = () => Math.round(performance.now() - started);
  const seen = (window.__why = { inputs: [], messages: [] });
  for (const type of ["pointerdown", "pointerup", "click", "keydown"]) addEventListener(type, (event) => {
    const target = event.target instanceof Element ? event.target : null;
    seen.inputs.push({ t: at(), type, key: event.key, x: event.clientX, y: event.clientY, trusted: event.isTrusted, target: target ? `${target.tagName} ${(target.getAttribute("aria-label") ?? target.textContent ?? "").trim().slice(0, 60)}` : String(event.target) });
  }, true);
  const found = (value, word, depth = 0) => {
    if (depth > 8 || value == null) return null;
    if (typeof value === "string") return value.includes(word) ? value : null;
    if (value instanceof ArrayBuffer) value = new Uint8Array(value);
    if (ArrayBuffer.isView(value)) return value.byteLength < 200000 ? found(new TextDecoder().decode(value.slice()), word, depth) : null;
    if (typeof value !== "object") return null;
    for (const [key, entry] of Object.entries(value)) {
      if (key === word && entry === true) return `${key}: true`;
      const hit = found(entry, word, depth + 1);
      if (hit) return hit;
    }
    return null;
  };
  const note = (direction, data) => {
    for (const word of ["flowEvalCancel", "halted"]) {
      const text = found(data, word);
      if (!text || seen.messages.length >= 400) continue;
      const index = Math.max(0, text.indexOf(word));
      seen.messages.push({ t: at(), direction, word, text: text.slice(Math.max(0, index - 200), index + 300).replace(/[^\x20-\x7e]+/g, " "), stack: direction === "out" ? new Error().stack.slice(0, 1500) : undefined });
    }
  };
  for (const prototype of [Worker.prototype, MessagePort.prototype]) {
    const send = prototype.postMessage;
    prototype.postMessage = function (message, ...rest) {
      if (!this.__why) { this.__why = true; this.addEventListener("message", (event) => note("in", event.data)); }
      note("out", message);
      return send.call(this, message, ...rest);
    };
  }
};
