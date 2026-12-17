/** 🔍 Reads bounded exact coordinator journal tails for the Draw paths under review. */
import assert from "node:assert/strict";
import { writeFile } from "node:fs/promises";
import {
  readHeadV1, readEventSpansV1, type FleetCursorV1, type FleetEventV1,
} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/📒️journal/🟦️.ts";

const [store, source, output] = Bun.argv.slice(2);
assert(store && source && output);
type Scoped = { path: string };
const cut = await Bun.file(source).json() as {
  snapshotHlc: string; checkpoints: Record<string, FleetCursorV1>;
  items: Scoped[]; heldScope: { items: Scoped[] };
};
const scopedPaths = new Set([...cut.items, ...cut.heldScope.items].map(({ path }) => path));
const scope = (path: string) => scopedPaths.has(path) || (
  path.startsWith("🧰️framework/🛍️products/💻️os/🔨️modules/") && path.endsWith(".rs") &&
  ["🗄️document-archive-load/", "💧️hydration/", "📥️staging/🪜️maintenance-ladder/"].some(folder => path.includes(folder))
);
const leads = await Promise.all(Object.entries(cut.checkpoints).map(async ([origin, start]) => ({
  origin, start, head: await readHeadV1(store, origin).catch(() => undefined),
})));
const stop = AbortSignal.timeout(45_000);
const result = [];
for (const { origin, start, head } of leads) {
  let cursor = start;
  let eventCount = 0;
  let incomplete: string | undefined;
  const matches: FleetEventV1[] = [];
  if (!head) {
    result.push({ origin, start, eventCount, incomplete: "head unavailable", matches });
    continue;
  }
  try {
    while (cursor.segment < head.segment || (cursor.segment === head.segment && cursor.bytes < head.bytes)) {
      if (eventCount >= 65_536) {
        incomplete = "event limit";
        break;
      }
      const batch = await readEventSpansV1(store, origin, cursor, 2, head, 4_096, stop);
      if (cursor.segment === batch.cursor.segment && cursor.bytes === batch.cursor.bytes) {
        incomplete = "journal cursor did not advance";
        break;
      }
      eventCount += batch.events.length;
      for (const event of batch.events) if (scope(event.path)) matches.push(event);
      cursor = batch.cursor;
    }
  } catch (error) {
    incomplete = error instanceof Error ? error.message : String(error);
  }
  result.push({ origin, start, head, end: cursor, eventCount, incomplete, matches });
}
await writeFile(output, JSON.stringify({ snapshotHlc: cut.snapshotHlc, result }, null, 2), { flag: "wx" });
console.log(JSON.stringify(result.map(({ origin, eventCount, incomplete, matches }) => ({
  origin, eventCount, incomplete, matches: matches.length,
}))));
