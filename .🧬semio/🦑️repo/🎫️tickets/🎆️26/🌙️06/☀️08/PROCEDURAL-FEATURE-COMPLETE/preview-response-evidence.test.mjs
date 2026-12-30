import { test, expect } from "bun:test";
import fixture from "./preview-response-fixture.json" with { type: "json" };
import { responseEvidence, declaredTotal, resourceTimingEvidence } from "./preview-response-evidence.mjs";
test("same-origin response evidence preserves distinct paths and honest declared totals", () => {
 const rows=fixture.responses.map(row=>responseEvidence(fixture.origin,row)).filter(Boolean);
 expect(rows.map(row=>row.path)).toEqual(fixture.paths);
 expect(rows[0].declaredLength).toBe(123);
 expect(rows[1].declaredLength).toBeNull();
 expect(declaredTotal(rows)).toBe(fixture.declaredTotal);
 expect(resourceTimingEvidence(fixture.origin,{name:fixture.responses[0].url,initiatorType:"script",startTime:2,responseEnd:5,transferSize:0,encodedBodySize:120,decodedBodySize:123})).toEqual({path:fixture.paths[0],initiatorType:"script",startTime:2,responseEnd:5,transferSize:0,encodedBodySize:120,decodedBodySize:123});
 expect(resourceTimingEvidence(fixture.origin,{name:fixture.responses[3].url})).toBeNull();
});
