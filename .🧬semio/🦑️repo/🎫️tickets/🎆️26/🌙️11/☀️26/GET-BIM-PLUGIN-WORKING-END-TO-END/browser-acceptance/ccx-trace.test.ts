/** 🧪️ The trace parsing and the table of `ccx-measure.ts` against `ccx-trace.json`, the sums against `d3-array`. */
import { describe, expect, it } from "bun:test";
import { sum } from "d3-array";
import baseline from "./ccx-1223e.json";
import { report, type Raw } from "./ccx-report.ts";
import fixture from "./ccx-trace.json";
import { countEdit, parseRun } from "./ccx-trace.ts";

const load = { loadAverage: [7.5, 0, 0] };
const sample = (name: string, ms: number, valid: boolean, detail: Record<string, unknown>) => ({ name, index: 0, ms, valid, detail, before: load, after: load });

describe("ccx trace", () => {
  for (const edit of fixture.edits) it(`counts ${edit.name}`, () => {
    const got = countEdit(edit.lines);
    expect(got).toEqual(edit.expected as unknown as ReturnType<typeof countEdit>);
    expect(got.computed).toBe(sum(edit.lines.flatMap((line) => Object.values(parseRun(line)?.computedByKind ?? {}))));
  });

  it("writes a drawn wall with a failed delete check into the times, and no counters for 1223e", () => {
    const times: Raw = { samples: [sample("wall.draw", 900, false, { drawn: true, firstChangeMs: 700 }), sample("wall.delete", 0, false, {})] };
    const table = report(times, { samples: [sample("wall.draw", 2000, false, { drawn: true, trace: fixture.edits[1]!.lines })] }, baseline);
    expect(table).toContain("| Wall edit until drawn | 1.57 s (1.18 to 3.0) | 15 to 25 | 900 ms (900 ms to 900 ms) | 1 | 7.5 to 7.5, median 7.5 | < 200 ms |");
    expect(table).toContain("| Open until the plan | 11.4 s (10.8 to 12.5) | 8 to 23, median 16 | not measured | 0 | not read | < 3 s |");
    expect(table).toContain("| UI refreshes (derived, lower bound) per wall edit (diagnostics ON) | no counters | n/a | 2 (2 to 2) | 1 | 7.5 to 7.5, median 7.5 | none |");
    expect(table).toContain("delete check failed on 1");
  });

  it("says that no trace lines were seen instead of counting zero", () => {
    expect(report({ samples: [] }, { samples: [sample("wall.draw", 2000, false, { trace: [] })] }, baseline)).toContain("| Inference runs per wall edit (diagnostics ON) | no counters | n/a | no trace lines seen | 0 | not read | none |");
  });
});
