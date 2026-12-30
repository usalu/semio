import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { documentLibraryFilesV1 } from "../🟦️.ts";
import { isPortableArchiveV1 } from "../../../../../../📡️spr/🧵️channel/📦️archive/📦️portable/🏷️magic/🟦️.ts";
import fixture from "./file-selection.json" with { type: "json" };

test("the Library fallback picker offers browser documents and portable archives", async () => {
  let accept = "";
  class Input extends EventTarget { type = ""; accept = ""; files: File[] = []; click() { accept = this.accept; this.dispatchEvent(new Event("cancel")); } remove() {} }
  const previous = Object.getOwnPropertyDescriptor(globalThis,"window");
  Object.defineProperty(globalThis,"window",{configurable:true,value:{document:{createElement:()=>new Input()}}});
  try {
    expect(await documentLibraryFilesV1.open(fixture.description)).toBeNull();
    using db = new Database(":memory:");
    const result = db.query("select '.semio-document' || ',' || '.semio-archive' as accept").get() as {accept:string};
    expect(result.accept).toBe(fixture.accept); expect(accept).toBe(result.accept);
    expect(isPortableArchiveV1(new TextEncoder().encode(fixture.magic))).toBe(true);
  } finally { if (previous) Object.defineProperty(globalThis,"window",previous); else delete (globalThis as {window?:unknown}).window; }
});

test("the native picker remains usable when suffixes are not accepted by its type filter", async () => {
  let options: unknown;
  const previous = Object.getOwnPropertyDescriptor(globalThis, "window");
  Object.defineProperty(globalThis, "window", { configurable: true, value: { showOpenFilePicker: async (value: unknown) => { options = value; throw new DOMException("Cancelled", "AbortError"); } } });
  try {
    expect(await documentLibraryFilesV1.open(fixture.description)).toBeNull();
    expect(options).toEqual({ multiple: false });
  } finally { if (previous) Object.defineProperty(globalThis, "window", previous); else delete (globalThis as { window?: unknown }).window; }
});
