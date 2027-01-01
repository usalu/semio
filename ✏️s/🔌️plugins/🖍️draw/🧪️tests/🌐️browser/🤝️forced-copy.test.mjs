/** 🧪️ The controlled handover filter drops only asks to the designated browser-store channel. */
import { expect, test } from "bun:test";
import { captureDrawRecoveryFileV1, forceUnresponsiveDrawOwnerV1, observeUnavailableDrawCustodyV1 } from "./🤝️forced-copy.mjs";

test("only the original store's handover asks are suppressed", () => {
  const previous = globalThis.BroadcastChannel, priorWindow = globalThis.window;
  class Channel {
    constructor(name) { this.name = name; this.listeners = []; }
    addEventListener(type, listener) { if (type === "message") this.listeners.push(listener); }
    send(data) { for (const listener of this.listeners) listener.call(this, { data }); }
  }
  globalThis.BroadcastChannel = Channel; globalThis.window = {};
  try {
    forceUnresponsiveDrawOwnerV1();
    const store = new Channel("semio-local-documents"), other = new Channel("other"); const seen = [];
    store.addEventListener("message", event => seen.push(["store",event.data]));
    other.addEventListener("message", event => seen.push(["other",event.data]));
    for (const data of [{handover:"ask"},{handover:"ready"},{presence:"writer"}]) store.send(data);
    other.send({handover:"ask"});
    expect(window.__drawForcedAsks).toBe(1);
    expect(seen).toEqual([["store",{handover:"ready"}],["store",{presence:"writer"}],["other",{handover:"ask"}]]);
  } finally { globalThis.BroadcastChannel = previous; globalThis.window = priorWindow; }
});

test("observes only nonblocking Draw custody refusals and preserves native callback results", async () => {
  const priorWindow = globalThis.window;
  const priorNavigator = Object.getOwnPropertyDescriptor(globalThis, "navigator");
  const calls = [];
  class Manager {
    async request(name, options, callback) {
      calls.push([name, options]);
      if (typeof options === "function") return options({ name });
      return callback(name.endsWith("busy") || name.endsWith("foreign") ? null : { name });
    }
  }
  const locks = new Manager();
  globalThis.window = {};
  Object.defineProperty(globalThis, "navigator", { configurable: true, value: { locks } });
  try {
    const prefix = "semio-local-documents-custody:";
    observeUnavailableDrawCustodyV1(prefix);
    const options = { mode: "exclusive", ifAvailable: true };
    const refusal = new Error("busy");
    await expect(locks.request(prefix + "busy", options, lock => {
      expect(lock).toBeNull();
      throw refusal;
    })).rejects.toBe(refusal);
    expect(await locks.request(prefix + "free", options, lock => lock.name)).toBe(prefix + "free");
    expect(await locks.request("other:foreign", options, lock => lock)).toBeNull();
    expect(await locks.request(prefix + "busy", {}, lock => lock)).toBeNull();
    expect(await locks.request(prefix + "only-callback", lock => lock.name)).toBe(prefix + "only-callback");
    expect([...window.__drawCustodyRefusals]).toEqual([[prefix + "busy", 1]]);
    expect(calls.map(([name]) => name)).toHaveLength(5);
  } finally {
    globalThis.window = priorWindow;
    if (priorNavigator) Object.defineProperty(globalThis, "navigator", priorNavigator);
    else delete globalThis.navigator;
  }
});

test("captures only a closed portable write while requiring live activation at the picker", async () => {
  const priorWindow = globalThis.window;
  const descriptor = Object.getOwnPropertyDescriptor(globalThis, "navigator");
  const activation = { isActive: false };
  globalThis.window = {};
  Object.defineProperty(globalThis, "navigator", { configurable: true, value: { userActivation: activation } });
  try {
    captureDrawRecoveryFileV1();
    await expect(window.showSaveFilePicker({ suggestedName: "drawing.semio-document" })).rejects.toMatchObject({ name: "SecurityError" });
    activation.isActive = true;
    const target = await window.showSaveFilePicker({ suggestedName: "drawing.semio-document" });
    activation.isActive = false;
    const writer = await target.createWritable();
    const file = new Blob(["portable fixture"], { type: "application/vnd.semio.document" });
    await writer.write(file);
    expect(window.__drawRecoveryFile).toBeUndefined();
    await writer.close();
    expect(window.__drawRecoveryFile).toEqual({ name: "drawing.semio-document", file });
    const retry = await target.createWritable();
    await retry.write(new Blob(["discard"]));
    await retry.abort();
    expect(window.__drawRecoveryFile.file).toBe(file);
  } finally {
    globalThis.window = priorWindow;
    if (descriptor) Object.defineProperty(globalThis, "navigator", descriptor);
    else delete globalThis.navigator;
  }
});
