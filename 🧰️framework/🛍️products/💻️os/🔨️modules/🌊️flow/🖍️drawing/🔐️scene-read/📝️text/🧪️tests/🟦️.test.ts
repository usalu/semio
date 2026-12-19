import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import Ajv2020 from "ajv/dist/2020.js";
import { JSDOM } from "jsdom";

const read = (path: string) => JSON.parse(readFileSync(new URL(path, import.meta.url), "utf8"));
const fixture = read("🔣️.json"), schema = read("../🧬️schema/🔣️.json");
const utf8 = new TextEncoder();

test("portable text read contract preserves bounded Unicode and source identity", () => {
  expect(new Ajv2020({ strict: false }).compile(schema)(fixture)).toBe(true);
  const bytes = utf8.encode(fixture.text.content);
  expect(bytes.length).toBe(fixture.bounds.utf8Bytes);
  let offset = 0;
  for (const page of fixture.reads) {
    expect(page.offset).toBe(offset);
    const chunk = utf8.encode(page.text);
    expect(chunk.length).toBeLessThanOrEqual(fixture.bounds.maxBytesPerTurn);
    expect([...bytes.slice(page.offset, page.next)]).toEqual([...chunk]);
    offset = page.next;
  }
  expect(offset).toBe(bytes.length);
  expect(fixture.reads.map((row: { text: string }) => row.text).join("")).toBe(fixture.text.content);
  expect(fixture.cancel.afterReads).toBeLessThan(fixture.reads.length);
  expect(fixture.cancel.publish).toBe(false);
  for (const stale of fixture.stale) {
    expect(stale.owner !== fixture.source.owner || stale.epoch !== fixture.source.epoch).toBe(true);
    expect(stale.publish).toBe(false);
  }
});

test("independent XML parser preserves authored SVG text and affine baseline", () => {
  const document = new JSDOM(fixture.svg.document, { contentType: "image/svg+xml" }).window.document;
  const text = document.querySelector("text")!;
  expect(text.textContent).toBe(fixture.text.content);
  expect(text.getAttribute("font-family")).toBe(fixture.text.family);
  expect(Number(text.getAttribute("font-size"))).toBe(fixture.text.size);
  expect(text.getAttribute("transform")).toBe(`matrix(${fixture.text.transform.join(" ")})`);
  const [a, b, c, d, e, f] = fixture.text.transform;
  const x = Number(text.getAttribute("x")), y = Number(text.getAttribute("y"));
  expect([a * x + c * y + e, b * x + d * y + f]).toEqual(fixture.svg.baseline);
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
  expect(cases.reply.text.content).toBe(fixture.text.content);
  expect(cases.reply.text.transform).toEqual(fixture.text.transform);
});
