import { writeSync } from "node:fs";
import { pathToFileURL } from "node:url";

const entry = process.argv[2];
process.argv.splice(2, 1);
const pause = new Int32Array(new SharedArrayBuffer(4));
/** 🚰 Writes the whole buffer to a descriptor synchronously, waiting out EAGAIN from non-blocking pipes. */
const drain = (descriptor, text) => {
  let rest = Buffer.from(text);
  while (rest.length > 0) {
    try { rest = rest.subarray(writeSync(descriptor, rest)); }
    catch (error) { if (error.code !== "EAGAIN") throw error; Atomics.wait(pause, 0, 0, 5); }
  }
};
console.error = (...values) => drain(2, `${values.join(" ")}\n`);
await import(pathToFileURL(entry).href);
