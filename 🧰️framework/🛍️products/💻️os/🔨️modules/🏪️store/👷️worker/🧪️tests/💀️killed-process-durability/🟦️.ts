/** 💀️ LAW: a store worker process killed at any step between an edit, its outbox commit, the folder write and the hub
 * acknowledgement loses nothing its outbox committed, stores an atomic group whole or not at all, and applies nothing twice.
 * The oracle is SQLite: the ids the folder and the hub hold are read back from their tables, keyed by id. */
import { expect, test } from "bun:test";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import fixtures from "./🧫️fixtures/🔣️.json";

const child = join(import.meta.dir, "📥️child", "🟦️.ts");

async function life(directory: string, mode: "author" | "reopen", lane: string, kind: string, cut = "") {
  const spawned = Bun.spawn([process.execPath, child, directory, mode, lane, kind, cut], { stdout: "pipe", stderr: "pipe" });
  const [output, errors, code] = await Promise.all([new Response(spawned.stdout).text(), new Response(spawned.stderr).text(), spawned.exited]);
  return { output, errors, code, killed: spawned.signalCode === "SIGKILL" };
}

const reaches = (lane: string, cut: string) => lane === "folder-hub" || cut !== "hub-logged-unanswered";

for (const lane of fixtures.lanes)
  for (const { kind, ids } of fixtures.edits)
    for (const { cut, stored } of fixtures.cuts.filter((row) => reaches(lane, row.cut)))
      test(`${lane} ${kind} killed at ${cut}`, async () => {
        const directory = mkdtempSync(join(tmpdir(), "semio-killed-"));
        try {
          const author = await life(directory, "author", lane, kind, cut);
          expect(author.killed, author.errors).toBe(true);
          const reopened = await life(directory, "reopen", lane, kind);
          expect(reopened.code, reopened.errors).toBe(0);
          const result = JSON.parse(reopened.output);
          const expected = stored && cut !== "removal-committed" ? ids : [];
          expect(result.restored).toEqual(expected);
          expect(result.replayed.flat()).toEqual(expected);
          expect(result.replayed.length).toBe(expected.length === 0 ? 0 : 1);
          expect([result.folder, result.hub, result.pending, result.stored]).toEqual([stored ? ids : [], stored && lane === "folder-hub" ? ids : [], 0, 0]);
          const third = JSON.parse((await life(directory, "reopen", lane, kind)).output);
          expect([third.restored, third.replayed, third.folder, third.hub]).toEqual([[], [], result.folder, result.hub]);
        } finally {
          rmSync(directory, { recursive: true, force: true });
        }
      });
