/** 🧪 Verifies that every download outcome removes its Playwright listeners. */
import assert from "node:assert/strict";
import { EventEmitter } from "node:events";
import { readFileSync } from "node:fs";
import { awaitLayoutDownload } from "./layout-download-wait.mjs";

const cases = JSON.parse(readFileSync(new URL("./layout-download-wait.json", import.meta.url), "utf8"));
for (const item of cases) {
  const page = new EventEmitter();
  const result = awaitLayoutDownload(page, "exportSvg", () => {
    for (const event of item.events) {
      switch (event.name) {
        case "console":
          page.emit("console", { type: () => event.type, text: () => event.payload });
          break;
        case "pageerror":
          page.emit("pageerror", new Error(event.payload));
          break;
        case "download":
          page.emit("download", event.payload);
          break;
        case "invoke":
          throw new Error(event.payload);
      }
    }
  }, 50);
  if (item.fault) {
    await assert.rejects(result, error => error.message.includes(item.fault), item.name);
  } else {
    assert.equal(await result, item.expect, item.name);
  }
  assert.deepEqual(page.eventNames(), [], item.name);
}
console.log(cases.length + " download wait fixtures passed");
