import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import { bindingRosterKeyV1, retiredBindingsV1, spawnedIdOfWindowInstanceV1 } from "../../🧱️elements/🐚️Shell/🗃️state-shapes/program-owner.ts";
import { ownedByReplacedInstanceV1, staleAfterReplacementV1, windowKeyRetiredV1 } from "../../🧱️elements/🐚️Shell/🗃️state-shapes/🟦️.ts";
import fixture from "./🧫️program-owner.json" with { type: "json" };

import bindings from "./🧫️binding-roster.json" with { type: "json" };

type Case = readonly [string, string, string[], string | null, string, string[], string[], boolean, boolean, boolean];

test.each(fixture as Case[])("%s", (_name, key, roster, expected, programId, removed, liveWindowIds, retired, replaced, stale) => {
  const oracle = new Database(":memory:");
  try {
    const longest = oracle.query<{ id: string }, [string, string]>(`
      select value as id from json_each(?)
      where substr(?, 1, length(value) + 2) = (value || '::')
      order by length(value) desc limit 1
    `).get(JSON.stringify(roster), key);
    expect(longest?.id ?? null).toBe(expected);
    expect(spawnedIdOfWindowInstanceV1(key, roster)).toBe(expected);
    expect(windowKeyRetiredV1(key, { windowIds: removed, programIds: [programId], roster })).toBe(retired);
    expect(ownedByReplacedInstanceV1(key, { programId, liveWindowIds, roster })).toBe(replaced);
    expect(staleAfterReplacementV1(key, { programId, liveWindowIds, roster })).toBe(stale);
  } finally { oracle.close(); }
});

type BindingRow = readonly [string, string, string, number, string];
const identity = ([id, pluginId, appId, instanceId, label]: BindingRow) => ({ id, pluginId, appId, instanceId, label });

test.each(bindings)("binding roster $name", ({ prior: before, next: after, expired, sameKey }) => {
  const prior = (before as BindingRow[]).map(identity), next = (after as BindingRow[]).map(identity);
  const oracle = new Database(":memory:");
  try {
    const found = oracle.query<{ position: number }, [string, string]>(`
      select previous.key as position from json_each(?) as previous
      where not exists (
        select 1 from json_each(?) as live
        where live.value -> '$.id' = previous.value -> '$.id'
          and live.value -> '$.pluginId' = previous.value -> '$.pluginId'
          and live.value -> '$.appId' = previous.value -> '$.appId'
          and live.value -> '$.instanceId' = previous.value -> '$.instanceId'
      ) order by previous.key
    `).all(JSON.stringify(prior), JSON.stringify(next));
    expect(found.map(row => row.position)).toEqual(expired);
    const retired = retiredBindingsV1(prior, next);
    expect(retired).toEqual(expired.map(index => prior[index]));
    retired.forEach((value, index) => expect(value).toBe(prior[expired[index]!]));
    expect(bindingRosterKeyV1(prior) === bindingRosterKeyV1(next)).toBe(sameKey);
  } finally { oracle.close(); }
});
