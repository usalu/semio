import { expect, test } from "bun:test";
import Ajv from "ajv";
import { unzipSync } from "fflate";
import fixture from "./🔣️notice.json";
import { deliverIconExport } from "../../📤️export/📬️delivery/🟦️.ts";

const schema = { type: "object", required: ["version", "filenames", "bundle", "failure"], properties: { version: { const: 1 }, filenames: { type: "array", items: { type: "string" }, minItems: 2 }, bundle: { type: "string" }, failure: { type: "string" } }, additionalProperties: false };
const items = fixture.filenames.map(filename => ({ filename, request: { format: "svg" } }));

test("an export is announced only after its real bundle is handed out", async () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  const events: string[] = [];
  const outcome = await deliverIconExport(items, { owner: "shooting", locale: () => "en", render: async () => ({ dataUrl: "data:image/svg+xml,%3Csvg%2F%3E" }), download: file => { events.push(`download:${file.filename}`); expect(Object.keys(unzipSync(file.bytes))).toEqual(fixture.filenames); }, copy: async () => {}, yieldToHost: async () => {}, announce: (text, status) => { if (status) events.push(`${status}:${text}`); } });
  expect(outcome).toBe("done");
  expect(events).toEqual([`download:${fixture.bundle}`, `done:Exported “${fixture.bundle}”.`]);
});

test("a failed download never announces a successful export", async () => {
  const statuses: string[] = [];
  const outcome = await deliverIconExport(items, { owner: "shooting", locale: () => "en", render: async () => ({ dataUrl: "data:image/svg+xml,%3Csvg%2F%3E" }), download: () => { throw Error(fixture.failure); }, copy: async () => {}, yieldToHost: async () => {}, announce: (_text, status) => { if (status) statuses.push(status); } });
  expect(outcome).toBe("failed");
  expect(statuses).toEqual(["failed"]);
});

test("clipboard delivery announces success only after the copy completes", async () => {
  const events: string[] = [];
  const outcome = await deliverIconExport([{ filename: "Front.svg", request: { delivery: "clipboard" } }], { owner: "shooting", locale: () => "de", render: async request => request.format === "svg" ? { dataUrl: "data:image/svg+xml,%3Csvg%2F%3E", svgMarkup: "<svg/>" } : { dataUrl: "data:image/png;base64,cG5n" }, download: () => { throw Error("unexpected download"); }, copy: async () => { events.push("copy"); }, yieldToHost: async () => {}, announce: (text, status) => { if (status) events.push(`${status}:${text}`); } });
  expect(outcome).toBe("done");
  expect(events).toEqual(["copy", "done:Zeichnung in die Zwischenablage kopiert."]);
});
