/** ⏳️ Contract: while local changes wait, a turn writes new files from the store for the short slice, and for the long slice once a backlog waits, so a machine that is edited all day still drains it.
 * @see ../🟦️.ts `inboundSliceV1`
 * @see ./🧫️fixtures/⏳️inbound-slice.json */
import {expect,test} from "bun:test";
import fixture from "./🧫️fixtures/⏳️inbound-slice.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {inboundSliceV1,inboundYieldsV1} from "../🟦️.ts";

test("the shared cases and the schema agree on the slices",()=>{
 expect(fixture.inboundSliceMilliseconds).toBe(schema.definitions.Publish.const.inboundSliceMilliseconds);
 expect(fixture.backlogEntries).toBe(schema.definitions.Publish.const.backlogEntries);
 expect(fixture.backlogSliceMilliseconds).toBe(schema.definitions.Publish.const.backlogSliceMilliseconds);
 for(const row of fixture.cases)expect([row.name,inboundSliceV1(row.queued,row.slice)]).toEqual([row.name,row.expected]);
});

test("a backlog of 100 000 entries is written for 90 s of every turn, not 2 s, while local changes wait",()=>{
 expect(inboundYieldsV1(5000,inboundSliceV1(100_000,2000),true)).toBe(false);
 expect(inboundYieldsV1(90_000,inboundSliceV1(100_000,2000),true)).toBe(true);
 expect(inboundYieldsV1(5000,inboundSliceV1(100,2000),true)).toBe(true);
 expect(inboundYieldsV1(60_000,inboundSliceV1(100_000,2000),false)).toBe(false);
});
