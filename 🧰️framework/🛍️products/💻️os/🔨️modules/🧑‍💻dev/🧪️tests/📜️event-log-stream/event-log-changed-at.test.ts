/** 🕰️ A folder document's change time is read off its journal, without any write of its own. */
import { expect, spyOn, test } from "bun:test";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { appendArchive, eventLogPath, readArchiveChangedAtMs } from "../../🔌️vite-plugins/🗄️backbone-storage/📜️event-log/🟦️.ts";
import { encodeDocumentArchiveBytes } from "../../../../../../🔨️modules/🪢️wire-contracts/🟦️.ts";

test("the journal's newest record of a document says when it was last changed, as the platform's clock stamped it", () => {
  const folder = mkdtempSync(join(tmpdir(), "semio-event-log-"));
  const clock = spyOn(Date, "now");
  try {
    const path = eventLogPath(folder);
    expect(readArchiveChangedAtMs(path, "doc-1")).toBeNull();
    const archive = encodeDocumentArchiveBytes({ parent_pack: [1], parent_spr: [2], members: [] });
    clock.mockReturnValue(1_000);
    appendArchive(path, "doc-1", "s.test", archive);
    clock.mockReturnValue(2_000);
    appendArchive(path, "doc-2", "s.test", archive);
    clock.mockReturnValue(3_000);
    appendArchive(path, "doc-1", "s.test", archive);
    expect([readArchiveChangedAtMs(path, "doc-1"), readArchiveChangedAtMs(path, "doc-2"), readArchiveChangedAtMs(path, "absent")]).toEqual([3_000, 2_000, null]);
  } finally {
    clock.mockRestore();
    rmSync(folder, { recursive: true, force: true });
  }
});
