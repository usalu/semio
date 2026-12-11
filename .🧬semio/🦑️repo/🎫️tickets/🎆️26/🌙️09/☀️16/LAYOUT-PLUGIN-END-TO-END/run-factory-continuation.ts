import assert from "node:assert/strict";
import { closedBrowserComponentFactory } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📜️script.ts";

const bytes = Buffer.from("0061736d010000000105016000017f03020100070801046e65787400000a06010400412a0b", "hex");
const source = `export async function instantiate(getCoreModule, imports, instantiateCore = WebAssembly.instantiate) {
  const fetchCompile = url => fetch(url).then(WebAssembly.compileStreaming);
  if (!getCoreModule) getCoreModule = name => fetchCompile(new URL(name, import.meta.url));
  const module = await getCoreModule("counter.core.wasm");
  return (await instantiateCore(module, {})).exports;
}`;
const factory = await closedBrowserComponentFactory(source, [{ name: "counter.core.wasm", bytes }]);
const url = (suffix: string) => "data:text/javascript;base64," + Buffer.from(factory + "\nexport { instantiateFreshComponent };\n" + suffix).toString("base64");
const original = await WebAssembly.instantiate(bytes);
const running = await import(url(""));
assert.equal((await running.instantiateFreshComponent({})).next(), (original.instance.exports.next as () => number)());

const stopped = new AbortController();
const originalImmediate = globalThis.setImmediate;
const originalTimer = globalThis.setTimeout;
const originalCompile = WebAssembly.compile;
let continuations = 0, timers = 0, compilations = 0;
globalThis.setImmediate = ((run: () => void) => originalImmediate(() => { continuations++; stopped.abort(); run(); })) as typeof setImmediate;
globalThis.setTimeout = ((...args: Parameters<typeof setTimeout>) => { timers++; return originalTimer(...args); }) as typeof setTimeout;
WebAssembly.compile = async (...args) => { compilations++; return originalCompile(...args); };
try {
  const decoder = await import(url("// cancellation"));
  await assert.rejects(decoder.instantiateFreshComponent({}, { signal: stopped.signal }), /cancelled/);
  assert.deepEqual({ continuations, timers, compilations }, { continuations: 1, timers: 0, compilations: 0 });
  console.log("Closed browser factory matches the native Wasm export and cancels at its first task yield.");
} finally {
  globalThis.setImmediate = originalImmediate;
  globalThis.setTimeout = originalTimer;
  WebAssembly.compile = originalCompile;
}

if (process.env.SEMIO_FACTORY_CHROMIUM === "1") {
  const { repoToolCacheEnv } = await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts");
  process.env.PLAYWRIGHT_BROWSERS_PATH = repoToolCacheEnv(process.cwd()).PLAYWRIGHT_BROWSERS_PATH;
  const { chromium } = await import("playwright");
  const browser = await chromium.launch({ channel: "chromium", headless: true });
  try {
    const page = await browser.newPage();
    const result = await page.evaluate(async ({ native, stopped }) => {
      const completed = await import(native);
      const value = (await completed.instantiateFreshComponent({})).next();
      const decode = new AbortController();
      const OriginalChannel = globalThis.MessageChannel;
      const timer = globalThis.setTimeout;
      let yields = 0, timers = 0;
      globalThis.MessageChannel = class extends OriginalChannel {
        constructor() {
          super();
          this.port1.addEventListener("message", () => { yields++; decode.abort(); });
        }
      };
      globalThis.setTimeout = (...args) => { timers++; return timer(...args); };
      try {
        const decoder = await import(stopped);
        try {
          await decoder.instantiateFreshComponent({}, { signal: decode.signal });
          return { value, yields, timers, cancelled: false };
        } catch (error) {
          return { value, yields, timers, cancelled: /cancelled/.test(String(error)) };
        }
      } finally { globalThis.MessageChannel = OriginalChannel; globalThis.setTimeout = timer; }
    }, { native: url("// chromium"), stopped: url("// chromium cancellation") });
    assert.deepEqual(result, { value: 42, yields: 1, timers: 0, cancelled: true });
    console.log("Chromium completed the same Wasm export and cancelled during the first MessageChannel yield.");
  } finally { await browser.close(); }
}
