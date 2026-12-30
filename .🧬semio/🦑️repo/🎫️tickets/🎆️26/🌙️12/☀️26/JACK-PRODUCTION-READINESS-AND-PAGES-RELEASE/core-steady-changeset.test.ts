import { expect, test } from "bun:test";
import { coreShortChangesetV1 } from "./core-short-changeset";
import pins from "./core-steady-pins.json";

test("loads the exact refined post-r capsule from short physical paths", async () => {
  const steady = await coreShortChangesetV1(process.cwd(), "steady");
  expect(steady.stage.id).toBe("core-steady");
  expect(steady.entries.map(({path,base,after})=>({path,base,after}))).toEqual(pins.candidate);
  const former = await coreShortChangesetV1(process.cwd());
  const old = new Map(former.entries.map(entry=>[entry.path,entry]));
  expect(steady.entries.filter(entry=>old.get(entry.path)?.after!==entry.after)).toHaveLength(3);
  expect(steady.entries.map(entry=>entry.base)).toEqual(former.entries.map(entry=>entry.base));
});
