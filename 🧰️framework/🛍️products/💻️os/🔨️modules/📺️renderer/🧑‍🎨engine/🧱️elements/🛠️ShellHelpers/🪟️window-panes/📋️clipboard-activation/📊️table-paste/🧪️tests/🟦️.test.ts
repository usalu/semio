import { expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import fixture from "./🔣️.json";
import { htmlClipboardItemTextV1, htmlClipboardTableTextV1 } from "../🟦️.ts";
import { armSystemPaste, readSystemClipboardText } from "../../🟦️.ts";

const document = new JSDOM("<!doctype html>").window.document;

test("converts neutral tables to exact bounded portable text", () => {
  for (const row of fixture.cases) expect(htmlClipboardTableTextV1(row.html, document), row.name).toBe(row.tsv);
  expect(htmlClipboardTableTextV1("<p>nothing</p>", document)).toBeUndefined();
  expect(htmlClipboardTableTextV1("<table><tr></tr></table>", document)).toBe('""');
  expect(htmlClipboardTableTextV1("<table><tr><td>A<script>ignored</script><style>ignored</style>B</td></tr></table>", document)).toBe("AB");
  expect(htmlClipboardTableTextV1("<table><tr><td>outer<table><tr><td>inner</td></tr></table></td></tr></table>", document)).toBeUndefined();
  expect(htmlClipboardTableTextV1("<table><tr><td rowspan=0>x</td></tr></table>", document)).toBeUndefined();
  expect(htmlClipboardTableTextV1("<table><tr><td>" + "x".repeat(1_048_577) + "</td></tr></table>", document)).toBeUndefined();
  expect(htmlClipboardTableTextV1("<table><tr><td colspan=1000 rowspan=1000>x</td></tr></table>", document)).toBeUndefined();
});

test("reads bounded HTML clipboard items and tolerates refusal", async () => {
  const item = (html: string) => ({ types: ["text/html"], getType: async () => new Blob([html], { type: "text/html" }) });
  const clipboard = (items: unknown[]) => ({ read: async () => items }) as unknown as Clipboard;
  expect(await htmlClipboardItemTextV1(clipboard([item(fixture.cases[0]!.html)]), document)).toBe(fixture.cases[0]!.tsv);
  expect(await htmlClipboardItemTextV1(clipboard([{ types: ["text/plain"] }]), document)).toBeUndefined();
  expect(await htmlClipboardItemTextV1(clipboard([{ types: ["text/html"], getType: async () => { throw Error("denied"); } }]), document)).toBeUndefined();
  let accessed = false;
  const oversized = { types: ["text/html"], getType: async () => ({ size: 1_048_577, text: async () => { accessed = true; return ""; } }) };
  expect(await htmlClipboardItemTextV1(clipboard([oversized]), document)).toBeUndefined();
  expect(accessed).toBe(false);
});


test("the real paste listener prefers plain text and routes HTML-only tables", () => {
  const previous = Object.getOwnPropertyDescriptor(globalThis, "document");
  Object.defineProperty(globalThis, "document", { configurable: true, value: document });
  try {
    for (const [plain, expected] of [["plain", "plain"], ["", fixture.cases[0]!.tsv]]) {
      const target = new EventTarget();
      let seen: string | null | undefined;
      armSystemPaste(target, value => { seen = value; });
      const event = new Event("paste", { cancelable: true });
      Object.defineProperty(event, "clipboardData", { value: { items: [], files: [], getData: (type: string) => type === "text/plain" ? plain : fixture.cases[0]!.html } });
      target.dispatchEvent(event);
      expect(seen).toBe(expected);
      expect(event.defaultPrevented).toBe(true);
    }
  } finally {
    if (previous) Object.defineProperty(globalThis, "document", previous);
    else Reflect.deleteProperty(globalThis, "document");
  }
});


test("the permitted clipboard read preserves plain text and falls back to HTML tables", async () => {
  const previousDocument = Object.getOwnPropertyDescriptor(globalThis, "document");
  const previousNavigator = Object.getOwnPropertyDescriptor(globalThis, "navigator");
  let plain = "";
  let reads = 0;
  const item = { types: ["text/html"], getType: async () => new Blob([fixture.cases[0]!.html], { type: "text/html" }) };
  Object.defineProperty(globalThis, "document", { configurable: true, value: document });
  Object.defineProperty(globalThis, "navigator", { configurable: true, value: { permissions: { query: async () => ({ state: "granted" }) }, clipboard: { readText: async () => plain, read: async () => { reads++; return [item]; } } } });
  try {
    expect(await readSystemClipboardText()).toBe(fixture.cases[0]!.tsv);
    expect(reads).toBe(1);
    plain = "unmodified plain text";
    expect(await readSystemClipboardText()).toBe(plain);
    expect(reads).toBe(1);
  } finally {
    if (previousDocument) Object.defineProperty(globalThis, "document", previousDocument); else Reflect.deleteProperty(globalThis, "document");
    if (previousNavigator) Object.defineProperty(globalThis, "navigator", previousNavigator); else Reflect.deleteProperty(globalThis, "navigator");
  }
});
