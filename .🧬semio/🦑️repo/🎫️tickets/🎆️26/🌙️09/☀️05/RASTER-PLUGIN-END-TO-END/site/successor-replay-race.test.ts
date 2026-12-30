/** 🧪️ The replay owner must retain edits across stale archive events and successive crashes. */
import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { join } from "node:path";
import law from "./successor-replay-race.json";
import schema from "./successor-replay-race.schema.json";

const path = join(process.cwd(), "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚑️guest-recovery/🟦️.ts");
const bytes = (edits: readonly Uint8Array[]) => edits.map(edit => [...edit]);

test("the replay custody fixture obeys its language-neutral schema", () => {
  expect(new Ajv({ strict: true }).compile(schema)(law)).toBe(true);
});

test("a held event queued before replay ingress cannot retire it", async () => {
  const { GuestEditReplaysV1 } = await import(path);
  const replays = new GuestEditReplaysV1();
  replays.keep(law.document, [Uint8Array.from(law.first)]);
  replays.deliver(law.document, () => {});
  await replays.confirm(law.document, async () => [], () => true);
  expect(bytes(replays.edits(law.document))).toEqual(law.staleHeldExpected);
});

test("a successor crash preserves both predecessor and successor unwritten edits", async () => {
  const { GuestEditReplaysV1 } = await import(path);
  const replays = new GuestEditReplaysV1();
  replays.keep(law.document, [Uint8Array.from(law.first)]);
  replays.deliver(law.document, () => {});
  replays.keep(law.document, [...replays.edits(law.document), Uint8Array.from(law.second)]);
  expect(bytes(replays.edits(law.document))).toEqual(law.secondCrashExpected);
});

for (const fixture of law.archiveCases) test(fixture.name, async () => {
  const { GuestEditReplaysV1 } = await import(path);
  const edits = [law.first, law.second];
  const replays = new GuestEditReplaysV1();
  replays.keep(law.document, edits.map(edit => Uint8Array.from(edit)));
  replays.deliver(law.document, () => {});
  await replays.confirm(law.document, async () => fixture.covered, () => true);
  expect(bytes(replays.edits(law.document))).toEqual(fixture.remaining);
  using db = new Database(":memory:");
  const oracle = db.query(`
    SELECT e.value AS edit
    FROM json_each($edits) e
    WHERE EXISTS (
      SELECT 1 FROM json_each($cover) c
      LEFT JOIN json_each($cover) p ON p.key = c.key - 1
      WHERE c.value < 0 OR c.value >= json_array_length($edits) OR p.value >= c.value
    )
      OR NOT EXISTS (SELECT 1 FROM json_each($cover) c WHERE c.value = e.key)
    ORDER BY e.key`).all({ $edits: JSON.stringify(edits), $cover: JSON.stringify(fixture.covered) }) as { edit: string }[];
  expect(oracle.map(row => JSON.parse(row.edit))).toEqual(fixture.remaining);
});

test("an obsolete owner or replaced replay cannot consume the newest custody", async () => {
  const { GuestEditReplaysV1 } = await import(path);
  const replays = new GuestEditReplaysV1();
  replays.keep(law.document, [Uint8Array.from(law.first)]);
  replays.deliver(law.document, () => {});
  let current = true;
  const obsolete = replays.confirm(law.document, async () => [0], () => current);
  current = false;
  await obsolete;
  expect(bytes(replays.edits(law.document))).toEqual(law.staleHeldExpected);
  const earlier = replays.confirm(law.document, async () => [0], () => true);
  replays.keep(law.document, [...replays.edits(law.document), Uint8Array.from(law.second)]);
  replays.deliver(law.document, () => {});
  await earlier;
  expect(bytes(replays.edits(law.document))).toEqual(law.secondCrashExpected);
});

test("refused inspection leaves custody available to the next successor", async () => {
  const { GuestEditReplaysV1 } = await import(path);
  const replays = new GuestEditReplaysV1();
  replays.keep(law.document, [Uint8Array.from(law.first)]);
  replays.deliver(law.document, () => {});
  await expect(replays.confirm(law.document, async () => { throw new Error("refused"); }, () => true)).rejects.toThrow("refused");
  expect(bytes(replays.edits(law.document))).toEqual(law.staleHeldExpected);
});
