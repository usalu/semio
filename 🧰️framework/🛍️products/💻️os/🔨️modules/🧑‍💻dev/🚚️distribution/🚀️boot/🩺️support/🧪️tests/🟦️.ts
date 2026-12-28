import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { JSDOM } from "jsdom";
import { browserSupportV1, programStartedV1 } from "../🟨️.js";

const { cases, starts } = JSON.parse(readFileSync(new URL("./🔣️.json", import.meta.url), "utf8")) as { cases: { name: string; missing: string[]; expected: string }[]; starts: { name: string; body: string; started: boolean }[] };

for (const one of starts) {
  test(one.name, () => assert.equal(programStartedV1(new JSDOM(`<body>${one.body}</body>`).window.document), one.started));
}

for (const one of cases) {
  test(one.name, () => {
    const has = (feature: string) => !one.missing.includes(feature);
    class Worker {
      constructor(_url: string, options: { type: string }) { if (has("moduleWorkers")) void options.type; }
      terminate() {}
    }
    const view = {
      Worker,
      WebAssembly: { Suspending: has("Suspending") ? function () {} : undefined, promising() {}, compileStreaming() {} },
      DecompressionStream: has("DecompressionStream") ? function () {} : undefined,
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
