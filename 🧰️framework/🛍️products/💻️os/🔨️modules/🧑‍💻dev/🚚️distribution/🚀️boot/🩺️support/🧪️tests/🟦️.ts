import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { gzipSync } from "node:zlib";
import { JSDOM } from "jsdom";
import { browserSupportV1, programStartedV1 } from "../🟨️.js";

const { cases, starts, gzipText } = JSON.parse(readFileSync(new URL("./🔣️.json", import.meta.url), "utf8")) as { cases: { name: string; missing: string[]; expected: string }[]; starts: { name: string; body: string; started: boolean }[]; gzipText: string };

for (const one of starts) {
  test(one.name, () => assert.equal(programStartedV1(new JSDOM(`<body>${one.body}</body>`).window.document), one.started));
}

for (const one of cases) {
  test(one.name, () => {
    const has = (feature: string) => !one.missing.includes(feature);
    class Worker {
      constructor(_url: string, options: { type: string }) {
        if (has("moduleWorkers")) void options.type;
        if (!has("workerStartup")) throw new DOMException("Worker disabled", "SecurityError");
      }
      terminate() {}
    }
    const view = {
      Worker,
      WebAssembly: { Suspending: has("Suspending") ? function () {} : undefined, promising() {}, compileStreaming() {} },
      DecompressionStream: has("DecompressionStream") ? class {
        constructor(format: string) {
          if (format !== "gzip" || !has("gzip")) throw new TypeError("Unsupported compression format");
        }
      } : undefined,
      indexedDB: has("indexedDB") ? {} : undefined,
      navigator: { locks: has("locks") ? {} : undefined },
      get localStorage() {
        if (!has("localStorage")) throw new Error("SecurityError");
        return {};
      },
    };
    assert.equal(browserSupportV1(view), one.expected);
  });
}

test("the gzip format selected at startup decodes an independently generated frame", async () => {
  let decoder: DecompressionStream | undefined;
  class Worker {
    constructor(_url: string, options: { type: string }) { void options.type; }
    terminate() {}
  }
  const view = {
    Worker,
    WebAssembly: { Suspending() {}, promising() {}, compileStreaming() {} },
    DecompressionStream: class extends DecompressionStream {
      constructor(format: CompressionFormat) {
        super(format);
        decoder = this;
      }
    },
    indexedDB: {},
    navigator: { locks: {} },
    localStorage: {},
  };
  assert.equal(browserSupportV1(view), "full");
  assert.ok(decoder);
  const bytes = Uint8Array.from(gzipSync(gzipText));
  const decoded = await new Response(new Blob([bytes]).stream().pipeThrough(decoder)).text();
  assert.equal(decoded, gzipText);
});
