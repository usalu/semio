import { expect, it, vi } from "vitest";
import fixture from "./original-media-limit.json";
import { originalMediaFailureNoticeV1, pickOriginalMedia } from "../../🧱️elements/🔌️PluginRuntime/🚚️handle-turn-drive/original-media-pick.ts";
import { OriginalMediaReadRefusal } from "../../🧱️elements/🔌️PluginRuntime/🚚️handle-turn-drive/original-media-sender.ts";
import { documentTransferNoticeTextV1 } from "../../🧱️elements/🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts";

const loan = { operationId: "1".repeat(16), generation: "2".repeat(16), instanceId: 1, documentId: "note", baseRevision: "3".repeat(64) };

it.each(fixture.cases)("preserves the original-file limit at $size bytes", async ({ size, maximum, outcome, actualMaximum }) => {
  const reads = vi.fn((start: number, end: number) => ({ arrayBuffer: async () => new Uint8Array(end - start).buffer }));
  const source = { name: fixture.name, type: "application/octet-stream", size, slice: reads };
  const frames: string[] = [], finish = vi.fn();
  const controller = new AbortController();
  const result = await pickOriginalMedia({ kind: 1, maximumFileBytes: maximum, loan }, {
    current: () => true,
    cross: async frame => { frames.push(frame.kind); },
  }, async () => [source], () => true, () => ({ signal: controller.signal, progress: () => {}, finish })).catch(error => error);
  expect(finish).toHaveBeenCalledOnce();
  if (outcome === "complete") {
    expect(result).toBe("complete");
    expect(frames.at(0)).toBe("begin");
    expect(frames.at(-1)).toBe("complete");
    expect(reads).toHaveBeenCalled();
  } else {
    expect(result).toBeInstanceOf(OriginalMediaReadRefusal);
    expect(result).toMatchObject({ reason: "limit", maximumBytes: actualMaximum });
    expect(originalMediaFailureNoticeV1(result)).toBe("import-original-size-limit");
    expect(originalMediaFailureNoticeV1(result, false)).toBe("import-size-limit");
    expect(frames).toEqual(["cancel"]);
    expect(reads).not.toHaveBeenCalled();
  }
});

it("explains the exact original-file boundary in both languages", () => {
  expect(documentTransferNoticeTextV1("import-original-size-limit", fixture.name, "en", 5133)).toBe(fixture.en);
  expect(documentTransferNoticeTextV1("import-original-size-limit", fixture.name, "de", 5133)).toBe(fixture.de);
  expect(documentTransferNoticeTextV1("import-original-size-limit", fixture.name, "fr", 5133)).toContain(fixture.en);
  expect(documentTransferNoticeTextV1("import-original-size-limit", fixture.name, "fr", 5133)).toContain(fixture.de);
});
