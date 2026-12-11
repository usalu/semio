/** 🧯️ Decode the exact original failure payload observed from the frame worker. */
import { decodePackValue } from "../../../../../../../🧰️framework/🔨️modules/🎁️packs/🟦️.ts";

export function decodeOriginalFailure(bytes) {
  return JSON.parse(JSON.stringify(decodePackValue(Uint8Array.from(bytes)), (_key, value) =>
    typeof value === "bigint" ? value.toString() : value instanceof Uint8Array ? [...value] : value));
}

export function observeOriginalFrameFaults() {
  const NativeWorker = globalThis.Worker;
  const faults = [];
  globalThis.__semioOriginalFrameFaults = faults;
  globalThis.Worker = class extends NativeWorker {
    constructor(...args) {
      super(...args);
      this.addEventListener("message", event => {
        const failure = event.data?.originalFailure;
        if (event.data?.kind !== "fault" || failure?.format !== "pack" || !(failure.bytes instanceof Uint8Array)) return;
        faults.push({ code: event.data.code, detail: event.data.detail, bytes: Array.from(failure.bytes) });
      });
    }
  };
}
