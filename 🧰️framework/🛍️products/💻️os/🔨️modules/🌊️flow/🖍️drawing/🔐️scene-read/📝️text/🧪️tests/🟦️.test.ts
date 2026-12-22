import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import Ajv2020 from "ajv/dist/2020.js";
import { JSDOM } from "jsdom";

const read = (path: string) => JSON.parse(readFileSync(new URL(path, import.meta.url), "utf8"));
const fixture = read("🔣️.json"), schema = read("../🧬️schema/🔣️.json");

test("portable text read contract preserves bounded Unicode across every chunk size", () => {
  expect(new Ajv2020({ strict: false }).compile(schema)(fixture)).toBe(true);
  const bytes = new TextEncoder().encode(fixture.text.content);
  for (const chunk of fixture.chunks as number[]) {
    const decoder = new TextDecoder("utf-8", { fatal: true });
    let content = "";
    for (let offset = 0; offset < bytes.length; offset += chunk) content += decoder.decode(bytes.subarray(offset, offset + chunk), { stream: true });
    expect(content + decoder.decode()).toBe(fixture.text.content);
  }
});

test("independent XML serializer and parser preserve authored SVG text", () => {
  const { window } = new JSDOM("<svg xmlns='http://www.w3.org/2000/svg'><text/></svg>", { contentType: "image/svg+xml" });
  const authored = window.document.querySelector("text")!;
  authored.textContent = fixture.text.content;
  for (const [name, value] of [["x", fixture.text.x], ["y", fixture.text.y], ["font-size", fixture.text.size], ["font-family", fixture.text.family]]) authored.setAttribute(String(name), String(value));
  const text = new window.DOMParser().parseFromString(new window.XMLSerializer().serializeToString(window.document), "image/svg+xml").querySelector("text")!;
  expect(text.textContent).toBe(fixture.text.content);
  expect(text.getAttribute("font-family")).toBe(fixture.text.family);
  expect([Number(text.getAttribute("x")), Number(text.getAttribute("y")), Number(text.getAttribute("font-size"))]).toEqual([fixture.text.x, fixture.text.y, fixture.text.size]);
});

test("text capability binds every reply and cancellation to the full window authority", () => {
  const cases = read("📡️transport.json");
  const validate = new Ajv2020({ strict: false }).compile(read("../🧬️schema/📡️transport.json"));
  const keys = ["windowId", "windowKindId", "generation", "revision", "handle", "cancellationId"];
  for (const value of Object.values(cases) as Record<string, unknown>[]) {
    expect(validate(value)).toBe(true);
    for (const key of keys) {
      expect(value[key]).toBe(cases.request[key]);
      const missing = { ...value }; delete missing[key];
      expect(validate(missing)).toBe(false);
    }
  }
  expect(cases.reply.text).toMatchObject(fixture.text);
});
