import { expect, test } from "bun:test";
import { csvParseRows } from "d3-dsv";
import law from "./🧫️fixtures/capture.json";
import fixture from "./🧫️fixtures/semantic-retention.json";

test("portable capture fixture preserves the complete multistage EPW", () => {
  const records = Array.from({ length: law.extraRecordCopies + 1 }, () => fixture.records).flat();
  const canonical = [...fixture.headers, ...records.map(row => row.join(","))].join("\r\n") + "\r\n";
  const bytes = new TextEncoder().encode(canonical);
  expect(bytes.length).toBeGreaterThan(law.stageBytes);
  expect(bytes.length).toBeLessThan(law.maximumBytes);
  expect(csvParseRows(new TextDecoder("utf-8", { fatal: true }).decode(bytes)).slice(8)).toEqual(records);
  const firstRecord = csvParseRows(canonical)[8]!;
  expect(firstRecord.length * 2).toBeGreaterThan(law.fillTokensPerTurn);
  expect(law.cancelAfterTurns).toEqual([...law.cancelAfterTurns].sort((a, b) => a - b));
});
