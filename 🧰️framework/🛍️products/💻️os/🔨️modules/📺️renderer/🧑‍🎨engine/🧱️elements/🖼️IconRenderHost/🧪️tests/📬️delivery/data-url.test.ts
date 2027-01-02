import { expect, test } from "bun:test";
import { dataUrlBytes } from "../../📤️export/📬️delivery/data-url.ts";

test("decodes large encoded Unicode and base64 at chunk boundaries", () => {
  const text = "a".repeat(65534) + "🌍 café";
  const expected = new TextEncoder().encode(text);
  const uri = dataUrlBytes("data:text/plain," + encodeURIComponent(text));
  const base64 = dataUrlBytes("data:text/plain;base64," + Buffer.from(expected).toString("base64"));
  expect(uri.mimeType).toBe("text/plain");
  expect(uri.bytes).toEqual(expected);
  expect(base64.bytes).toEqual(expected);
});

test("batch passes a live progress callback and completes without progress reports", async () => {
  const { runIconExportBatch, iconExportJobsSnapshot } = await import("../../📤️export/🟦️.ts");
  const seen: number[] = [];
  const result = await runIconExportBatch([{ filename: "a.svg", request: 1 }, { filename: "b.svg", request: 2 }], {
    owner: "progress-test", locale: () => "en", yieldToHost: async () => {}, deliver: () => {},
    render: async (request, _signal, progress) => { if (request === 1) { progress(1, 2); seen.push(iconExportJobsSnapshot().find(row => row.owner === "progress-test")!.work); } return request; },
  });
  expect(seen).toEqual([0.5]);
  expect(result.outcome).toBe("done");
  expect(result.completed).toBe(2);
});
