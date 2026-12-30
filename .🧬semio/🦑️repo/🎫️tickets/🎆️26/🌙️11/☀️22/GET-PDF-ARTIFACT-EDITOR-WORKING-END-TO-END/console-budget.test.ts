import { expect, test } from "bun:test";
import { consoleBudget } from "./console-budget.ts";

test("bounded console records bytes and reports all discarded evidence", () => {
  const lines: string[] = [], faults: string[] = [];
  const capture = consoleBudget(6, line => lines.push(line), faults);
  capture.write("é"); capture.write("1234"); capture.write("x");
  for (let i = 0; i < 65; i++) capture.fault(String(i));
  expect(lines).toEqual(["é", "1234"]);
  expect(faults).toHaveLength(64);
  expect(capture.stats()).toEqual({ bytes: 6, dropped: 1, faultsDropped: 1, limit: 6 });
});

test("unbounded existing sessions retain every line and fault", () => {
  const lines: string[] = [], faults: string[] = [];
  const capture = consoleBudget(undefined, line => lines.push(line), faults);
  for (let i = 0; i < 65; i++) { capture.write("a"); capture.fault(String(i)); }
  expect(lines).toHaveLength(65); expect(faults).toHaveLength(65);
  expect(capture.stats().dropped).toBe(0);
});
