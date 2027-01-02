import { expect, it } from "vitest";
import law from "./original-media-source.json";
import { pickOriginalMedia } from "../../🧱️elements/🔌️PluginRuntime/🚚️handle-turn-drive/original-media-pick.ts";
import { originalMediaRequest, refuseUnboundOriginalText } from "../../🧱️elements/🔌️PluginRuntime/🚚️handle-turn-drive/original-media-wire.ts";

const loan = { operationId: "1".repeat(16), generation: "2".repeat(16), instanceId: 1, documentId: "note", baseRevision: "000000000000002a" + "3".repeat(48) };

it("admits only closed actor-issued source selectors", () => {
  for (const row of law.cases) {
    const rowLoan = row.name === "maximum-revision" ? { ...loan, baseRevision: "f".repeat(16) + "3".repeat(48) } : loan;
    const request = { loan: rowLoan, kind: 1, maximumFileBytes: 4096, ...(row.source === null ? {} : { source: row.source }) };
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

it("retires an unbound draft before opening the file picker", async () => {
  const request = originalMediaRequest({ loan, kind: 1, maximumFileBytes: 4096, source: law.cases[1]!.source }, 1);
  const frames: string[] = []; let selected = false;
  await expect(pickOriginalMedia(request, { current: () => true, cross: async frame => { frames.push(frame.kind); } }, async () => { selected = true; return []; }, () => true, () => { throw new Error("unexpected transfer"); })).rejects.toThrow("original-media.draft-unavailable");
  expect(selected).toBe(false); expect(frames).toEqual(["cancel"]);
});

it("does not mistake a file preparer for a bound text draft", async () => {
  const request = originalMediaRequest({ loan, kind: 1, maximumFileBytes: 4096, source: law.cases[1]!.source }, 1);
  const frames: string[] = []; let selected = false, prepared = false;
  await expect(pickOriginalMedia(request, { current: () => true, cross: async frame => { frames.push(frame.kind); } }, async () => { selected = true; return []; }, () => true, () => { throw new Error("unexpected transfer"); }, {
    async source() { prepared = true; throw new Error("unexpected preparation"); }, submit() { throw new Error("unexpected submission"); },
  })).rejects.toThrow("original-media.draft-unavailable");
  expect(selected).toBe(false); expect(prepared).toBe(false); expect(frames).toEqual(["cancel"]);
});

it("rejects a valid draft selector bound to a different revision", () => {
  const source = law.cases[1]!.source;
  expect(() => originalMediaRequest({ loan: { ...loan, baseRevision: "0".repeat(64) }, kind: 1, maximumFileBytes: 4096, source }, 1)).toThrow();
});
