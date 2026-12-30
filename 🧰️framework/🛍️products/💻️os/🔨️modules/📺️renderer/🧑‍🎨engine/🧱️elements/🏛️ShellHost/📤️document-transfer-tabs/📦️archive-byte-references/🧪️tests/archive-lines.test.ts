import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { archiveByteFileLinesV1, byteReferenceLinesV1 } from "../🟦️.ts";
import { parseStoredReferenceLine } from "../../../../../../../../../../🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";
import corpus from "./🔣️archive-lines.json" with { type: "json" };

function oracle(files: readonly string[]): string[] {
  const db = new Database(":memory:");
  const row = db.query("select group_concat(value || 'b', ',' order by value) as line from json_each(?1)").get(JSON.stringify(files)) as { line: string | null };
  db.close();
  return row.line === null ? [] : [row.line];
}

test.each(corpus.cases)("$name", async ({ app, files, lines, asked }) => {
  const named = files.map((file) => file.replace(/^([ab]):/, (_, key: "a" | "b") => `${key === "a" ? corpus.root : corpus.other}:`)), queries: string[] = [];
  const handle = { readDecodedState: async (_instance: number, query: { part: string }) => {
    queries.push(query.part);
    return { version: 1, generation: "1", incarnation: "1", revision: "0".repeat(64), references: named.map((file) => `${file}b`) };
  } };
  const answered = await archiveByteFileLinesV1(handle as never, app as never, 1, { parent_pack: new Uint8Array(), parent_spr: new Uint8Array(), members: [] }, new AbortController().signal);
  expect(queries).toEqual(asked);
  expect(answered).toEqual(lines ? oracle(named) : []);
});

test("more files than one line holds are named over several, each of them readable", () => {
  const files = Array.from({ length: 1024 }, (_, at) => ({ root: at.toString(16).padStart(64, "0"), byteSize: 1_000_000_000 }));
  expect(byteReferenceLinesV1(files).flatMap((line) => parseStoredReferenceLine(line)!)).toEqual(files);
});
