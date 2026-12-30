import { test, expect } from "bun:test";
import fixture from "./poc-retention-diagnostics.json" with { type: "json" };
import { boundedTrace, retentionConsoleRelevant } from "./poc-retention-diagnostics.mjs";
import { parseSmokeArgs } from "./poc-smoke-options.mjs";
test("bounded traces preserve order and disclose truncation",()=>{const trace=boundedTrace(fixture.capacity,fixture.maximumText);for(const text of fixture.events)trace.add({text});const result=trace.snapshot();expect(result.events.map(row=>row.text)).toEqual(fixture.expected);expect(result.dropped).toBe(fixture.dropped);});
test("diagnostic tracing requires the retention proof",()=>{expect(()=>parseSmokeArgs(["trial","--retention-diagnostics"])).toThrow();expect(parseSmokeArgs(["trial","--retention","--retention-diagnostics"]).retentionDiagnostics).toBe(true);});

import priorityFixture from "./poc-retention-priority.json" with { type: "json" };

test("retention faults survive unrelated turn churn", () => {
 const trace = boundedTrace(priorityFixture.capacity, priorityFixture.maximumText);
 for (const event of priorityFixture.events) trace.add(event);
 const result = trace.snapshot();
 expect(result.priority?.map(row => row.text)).toEqual(priorityFixture.expected);
 expect(result.events).toEqual(priorityFixture.events.slice(-2));
});

import staleRetryFixture from "./poc-stale-retry-priority.json" with { type: "json" };

test("stale retry evidence crosses ingress and survives a saturated tail", () => {
 const trace = boundedTrace(staleRetryFixture.capacity, staleRetryFixture.maximumText);
 for (const event of staleRetryFixture.events) if (retentionConsoleRelevant(event.text)) trace.add(event);
 expect(retentionConsoleRelevant(staleRetryFixture.excluded)).toBe(false);
 expect(trace.snapshot().priority.map(row => row.text)).toEqual(staleRetryFixture.expected);
 expect(trace.snapshot().dropped).toBe(3);
 expect(trace.snapshot().priorityDropped).toBe(0);
});
