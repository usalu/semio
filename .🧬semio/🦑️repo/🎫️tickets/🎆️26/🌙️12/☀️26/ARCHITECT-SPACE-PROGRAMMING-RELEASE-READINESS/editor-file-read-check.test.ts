/** 📂️ Checks the shared file reader against neutral editor ownership cases. */
import { expect, test } from "bun:test";
import { Buffer } from "node:buffer";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { act, createElement } from "react";
import { createRoot } from "react-dom/client";
import { JSDOM } from "jsdom";
import fixture from "./editor-file-read-cases.json" with { type: "json" };

const { useEditorFileReads } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📂️editor-files/🟦️.ts")).href);
const encode = (name: string) => `data:${fixture.mime};base64,${Buffer.from(name, "utf8").toString("base64")}`;

for (const row of fixture.cases) test(row.id, async () => {
  const { window } = new JSDOM("<!doctype html><main></main>");
  const globals = { window, document: window.document, FileReader: window.FileReader, IS_REACT_ACT_ENVIRONMENT: true };
  const old = Object.keys(globals).map(key => [key, Object.getOwnPropertyDescriptor(globalThis, key)] as const);
  for (const [key, value] of Object.entries(globals)) Object.defineProperty(globalThis, key, { value, configurable: true });

  const root = createRoot(window.document.querySelector("main")!);
  const completed: string[] = [];
  let errors = 0;
  let unmounted = false;
  let use: ReturnType<typeof useEditorFileReads>;
  const outstanding: Promise<void>[] = [];
  class TrackedFileReader extends window.FileReader {
    readAsDataURL(blob: Blob): void {
      outstanding.push(new Promise(done => this.addEventListener("loadend", () => done(), { once: true })));
      super.readAsDataURL(blob);
    }
  }
  Object.defineProperty(globalThis, "FileReader", { value: TrackedFileReader, configurable: true });
  function Harness() {
    use = useEditorFileReads();
    return createElement("output");
  }
  try {
    await act(async () => root.render(createElement(Harness)));
    for (const [index, value] of row.runs.entries()) {
      if (row.id === "replacement" && index > 0) use!.cancel();
      use!.read(new window.File([value], "program.txt", { type: fixture.mime }), data => completed.push(data), () => errors++);
    }
    if (row.id === "cancel") use!.cancel();
    if (row.id === "unmount") {
      act(() => root.unmount());
      unmounted = true;
    }
    await Promise.all(outstanding);
    expect(completed).toEqual(row.delivered.map(encode));
    expect(errors).toBe(0);
  } finally {
    if (!unmounted) act(() => root.unmount());
    for (const [key, descriptor] of old) {
      if (descriptor) Object.defineProperty(globalThis, key, descriptor);
      else Reflect.deleteProperty(globalThis, key);
    }
    window.close();
  }
});
