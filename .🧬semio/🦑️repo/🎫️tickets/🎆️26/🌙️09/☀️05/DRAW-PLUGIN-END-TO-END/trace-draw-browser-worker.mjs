import { createRequire } from "node:module";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [harness, ...args] = process.argv.slice(2);
if (!harness || !args.includes("--serve") || !args.includes("--output")) throw Error("Expected browser harness and arguments");
const entry = resolve(harness);
const { chromium } = createRequire(entry)("playwright");
const launch = chromium.launch.bind(chromium);
chromium.launch = async (...options) => {
  const browser = await launch(...options);
  const newContext = browser.newContext.bind(browser);
  browser.newContext = async (...contextOptions) => {
    const context = await newContext(...contextOptions);
    await context.addInitScript(() => {
      const BaseWorker = globalThis.Worker;
      const scalar = new Set(["actorId", "command", "eventKind", "id", "kind", "method", "patchId", "revision", "sequence", "source", "sourceId", "tag", "type"]);
      const nested = new Set(["args", "data", "event", "events", "message", "operation", "payload", "request", "response", "value"]);
      let remaining = 0;
      addEventListener("keydown", event => {
        if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === "v") remaining = 180;
      }, true);
      const describe = (value, depth = 0) => {
        if (depth > 4 || !value || typeof value !== "object" || ArrayBuffer.isView(value) || value instanceof ArrayBuffer) return undefined;
        if (Array.isArray(value)) return value.slice(0, 5).map(row => describe(row, depth + 1));
        const result = {};
        for (const [key, field] of Object.entries(value).slice(0, 30)) {
          if (scalar.has(key) && ["string", "number", "boolean"].includes(typeof field)) result[key] = typeof field === "string" ? field.slice(0, 100) : field;
          else if (nested.has(key)) result[key] = describe(field, depth + 1);
        }
        return Object.keys(result).length ? result : Object.keys(value).slice(0, 12);
      };
      const record = (direction, value) => {
        if (remaining <= 0) return;
        remaining--;
        console.debug("[draw-worker-trace] " + JSON.stringify({ time: Math.round(performance.now()), direction, message: describe(value) }));
      };
      globalThis.Worker = class extends BaseWorker {
        constructor(...options) {
          super(...options);
          this.addEventListener("message", event => record("worker-to-host", event.data));
        }
        postMessage(message, ...options) {
          record("host-to-worker", message);
          return super.postMessage(message, ...options);
        }
      };
    });
    context.on("page", page => page.on("console", message => {
      if (message.text().startsWith("[draw-worker-trace] ")) console.log(message.text());
    }));
    return context;
  };
  return browser;
};

process.argv = [process.argv[0], entry, ...args];
await import(pathToFileURL(entry).href);
