import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { paint2dFrameV1, createPaint2dFrameReaderV1, paint2dNeedsFitV1 } from "../🟦️.ts";
import fixture from "./cache.json";

test("frame projection parses once per current document and preserves fit transitions", () => {
  const db = new Database(":memory:");
  const oracle = db.query("SELECT CASE WHEN json_valid(?1) THEN json_type(?1,'$.canvas') ELSE NULL END AS canvas_type, CASE WHEN json_valid(?1) THEN json_array_length(?1,'$.layers') ELSE NULL END AS layers");
  let calls = 0;
  const read = createPaint2dFrameReaderV1(json => { calls++; return paint2dFrameV1(json); });
  let previous: ReturnType<typeof paint2dFrameV1> = null;
  for (const row of fixture.reads) {
    const input = row.json ?? undefined;
    const current = read(input);
    const facts = oracle.get(input ?? 'null') as { canvas_type: string | null; layers: number | null };
    expect(current?.layers ?? null).toBe(facts.canvas_type ? facts.layers : null);
    expect(current).toEqual(paint2dFrameV1(input));
    expect(paint2dNeedsFitV1(previous, current)).toBe(paint2dNeedsFitV1(previous, paint2dFrameV1(input)));
    expect(calls).toBe(row.calls);
    previous = current;
  }
  db.close();
});
