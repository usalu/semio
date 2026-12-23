import { expect, test } from "bun:test";
import { DOCUMENT_ARCHIVE_MAXIMUM_BYTES } from "@semio-tech/framework/wire-contracts";
import law from "./🧫️fixtures/📚️history-records/🔣️.json";

test("the archive history record bound is exactly the frames its byte ceiling can hold", () => {
  expect(DOCUMENT_ARCHIVE_MAXIMUM_BYTES).toBe(law.archiveMaximumBytes);
  expect(Math.floor(law.archiveMaximumBytes / law.minimumFrameBytes)).toBe(law.maximumRecords);
  for (const row of law.cases) {
    expect(row.records <= law.maximumRecords, row.name).toBe(row.accepted);
    expect(row.records * law.minimumFrameBytes <= law.archiveMaximumBytes, row.name).toBe(row.accepted);
  }
});
