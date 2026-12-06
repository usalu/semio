import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import fixture from "./🧫️splice-cases.json";

type Asset = [string, number[]];
type Event = { kind: string; payload: { assets: Asset[] } };
type Entry = { pendingAssets: Asset[] };

function workerSplice(): (entry: Entry, events: Event[]) => Event[] {
  const root = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../..");
  const source = readFileSync(resolve(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🔌️actor-loading-and-replies/🟦️.ts"), "utf8").replaceAll("\r\n", "\n");
  const start = source.indexOf("function spliceInstanceOpenAssets(");
  const end = source.indexOf("\n}\n", start) + 3;
  if (start < 0 || end < 3) throw Error("Worker asset splice required");
  return new Function(source.slice(start, end) + ";return spliceInstanceOpenAssets;")() as (entry: Entry, events: Event[]) => Event[];
}

test("the shipped worker preserves pending assets until its first open", () => {
  const splice = workerSplice();
  const db = new Database(":memory:");
  try {
    for (const row of fixture.cases) {
      const assets: Asset[] = [["font", [1, 2, 3]]];
      const entry: Entry = { pendingAssets: assets };
      let delivered = false;
      for (const turn of row.turns) {
        const events: Event[] = turn.map(kind => ({ kind, payload: { assets: [] } }));
        const result = splice(entry, events);
        const count = (db.query("select count(*) n from json_each(?) where value='instance-open'").get(JSON.stringify(turn)) as { n: number }).n;
        const opens = result.filter(event => event.kind === "instance-open");
        expect(opens.length, row.id).toBe(count);
        for (const open of opens) {
          expect(open.payload.assets, row.id).toEqual(delivered ? [] : assets);
          delivered = true;
        }
        expect(entry.pendingAssets, row.id).toEqual(delivered ? [] : assets);
      }
    }
  } finally {
    db.close();
  }
});
