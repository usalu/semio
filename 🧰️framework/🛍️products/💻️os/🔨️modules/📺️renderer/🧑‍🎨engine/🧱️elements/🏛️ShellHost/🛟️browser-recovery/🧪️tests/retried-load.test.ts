import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { createDocumentOpeningV1, openingPhaseTextV1, OPENING_RETRIES, retriedDocumentLoadV1 } from "../🟦️.ts";
import corpus from "./🔣️retried-load.json" with { type: "json" };

const failures: Readonly<Record<string, unknown>> = { retryable: { fault: { retryable: true } }, damaged: { fault: { retryable: false } }, unnamed: new Error("load") };

function oracle(written: readonly string[]): number {
  const db = new Database(":memory:");
  db.run("create table failures(attempt integer primary key, kind text)");
  written.forEach((kind, index) => db.run("insert into failures values(?, ?)", [index + 1, kind]));
  const row = db.query("with recursive runs(attempt) as (select 1 union all select attempt + 1 from runs where attempt <= ? and exists(select 1 from failures where failures.attempt = runs.attempt and kind = 'retryable')) select max(attempt) as attempts from runs").get(OPENING_RETRIES) as { attempts: number };
  db.close();
  return row.attempts;
}

test.each(corpus.cases)("$name", async ({ failures: written, attempts, retries, loads }) => {
  const told: number[] = [];
  let ran = 0;
  const outcome = await retriedDocumentLoadV1(async () => {
    const failure = written[ran++];
    if (failure !== undefined) throw failures[failure];
    return true;
  }, (attempt) => told.push(attempt), async () => {}).catch(() => false);
  expect([ran, told, outcome]).toEqual([attempts, retries, loads]);
  expect(oracle(written)).toBe(attempts);
});

test("the opening screen says that it tries again, in both languages", () => {
  const opening = createDocumentOpeningV1(() => 1);
  opening.loading("document");
  opening.counted("document", 3, 9);
  opening.retrying("document", 1);
  const state = opening.get();
  if (state?.kind !== "loading") throw new Error("loading expected");
  expect(openingPhaseTextV1(state, "en")).toBe("Trying again (1 of 2): Reading your document");
  expect(openingPhaseTextV1(state, "de")).toBe("Neuer Versuch (1 von 2): Ihr Dokument wird gelesen");
});
