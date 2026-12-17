import { expect, it } from "vitest";
import law from "./original-media-source.json";
import { originalMediaRequest, refuseUnboundOriginalText } from "../../🧱️elements/🔌️PluginRuntime/🚚️handle-turn-drive/original-media-wire.ts";

const loan = { operationId: "1".repeat(16), generation: "2".repeat(16), instanceId: 1, documentId: "note", baseRevision: "3".repeat(64) };

it("admits only closed actor-issued source selectors", () => {
  for (const row of law.cases) {
    const request = { loan, kind: 1, maximumFileBytes: 4096, ...(row.source === null ? {} : { source: row.source }) };
    if (row.valid) expect(originalMediaRequest(request, 1).source ?? null, row.name).toEqual(row.source);
    else expect(() => originalMediaRequest(request, 1), row.name).toThrow();
  }
});

it("retires an unbound draft loan without opening a file or claiming success", async () => {
  const request = originalMediaRequest({ loan, kind: 1, maximumFileBytes: 4096, source: law.cases[1]!.source }, 1);
  const frames: string[] = [];
  await expect(refuseUnboundOriginalText(request, { current: () => true, cross: async frame => { frames.push(frame.kind); } })).rejects.toThrow("original-media.draft-unavailable");
  expect(frames).toEqual(["cancel"]);
});

it("rejects a foreign instance and surfaces failed cancellation", async () => {
  const source = law.cases[1]!.source;
  expect(() => originalMediaRequest({ loan, kind: 1, maximumFileBytes: 4096, source }, 2)).toThrow("original-media.invalid-issued-request");
  const request = originalMediaRequest({ loan, kind: 1, maximumFileBytes: 4096, source }, 1);
  await expect(refuseUnboundOriginalText(request, { current: () => true, cross: async () => { throw new Error("retirement-failed"); } })).rejects.toThrow("retirement-failed");
});
