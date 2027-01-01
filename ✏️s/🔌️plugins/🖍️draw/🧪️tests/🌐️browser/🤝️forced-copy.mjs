/** 🤝️ Keeps one real Draw editor dirty while a second tab forcibly takes its browser writer lock. */
export function forceUnresponsiveDrawOwnerV1() {
  const add = BroadcastChannel.prototype.addEventListener;
  BroadcastChannel.prototype.addEventListener = function(type, listener, options) {
    if (type !== "message" || this.name !== "semio-local-documents" || typeof listener !== "function") return add.call(this, type, listener, options);
    return add.call(this, type, function(event) {
      if (event.data?.handover === "ask") { window.__drawForcedAsks = (window.__drawForcedAsks ?? 0) + 1; return; }
      return listener.call(this, event);
    }, options);
  };
}

/** 🔒️ Records native custody refusals without changing the lock request or its result. */
export function observeUnavailableDrawCustodyV1(prefix) {
  const request = navigator.locks.request;
  const refusals = new Map();
  window.__drawCustodyRefusals = refusals;
  navigator.locks.request = function(name, options, callback) {
    if (typeof name !== "string" || !name.startsWith(prefix) || options?.ifAvailable !== true || typeof callback !== "function") {
      return Reflect.apply(request, this, arguments);
    }
    return request.call(this, name, options, lock => {
      if (lock === null) refusals.set(name, (refusals.get(name) ?? 0) + 1);
      return callback(lock);
    });
  };
}

/** 💾️ Observes the native picker contract without opening an OS dialog. */
export function captureDrawRecoveryFileV1() {
  Object.defineProperty(window, "showSaveFilePicker", { configurable: true, value: async ({ suggestedName }) => {
    if (!navigator.userActivation.isActive) throw new DOMException("The picker requires a click", "SecurityError");
    return { async createWritable() {
      let file;
      return {
        async write(value) { file = value; },
        async close() { window.__drawRecoveryFile = { name: suggestedName, file }; },
        async abort() { file = undefined; },
      };
    } };
  } });
}
