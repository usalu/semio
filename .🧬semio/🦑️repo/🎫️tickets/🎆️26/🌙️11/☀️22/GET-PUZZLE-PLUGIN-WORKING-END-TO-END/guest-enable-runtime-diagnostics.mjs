/** 🔦️ Sets the preview2 guest environment before the real component is instantiated. */
import { _setEnv } from "../../../../../../../.cache/b/p/m/browser/prototype/modules/🪞️vendor/🤝️bytecode-alliance/🪟️preview2-shim/environment.js";
import { writeSync } from "node:fs";
const pause = new Int32Array(new SharedArrayBuffer(4));
/** 🚰 Writes the whole buffer to a descriptor synchronously, waiting out EAGAIN from non-blocking pipes. */
const drain = (descriptor, text) => {
  let rest = Buffer.from(text);
  while (rest.length > 0) {
    try { rest = rest.subarray(writeSync(descriptor, rest)); }
    catch (error) { if (error.code !== "EAGAIN") throw error; Atomics.wait(pause, 0, 0, 5); }
  }
};
console.log = (...values) => drain(1, `${values.join(" ")}\n`);
_setEnv({ SEMIO_RUNTIME_DIAGNOSTICS: "1" });
