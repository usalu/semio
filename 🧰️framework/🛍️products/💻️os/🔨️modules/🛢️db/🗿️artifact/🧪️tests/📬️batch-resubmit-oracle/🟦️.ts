/** 📬️ Independent oracle of the fixture `🧫️fixtures/📬️batch-resubmit`: SQLite's primary key and transaction rollback judge every batch. */
import { Database } from "bun:sqlite";
import { describe, expect, test } from "bun:test";
import fixture from "../🧫️fixtures/📬️batch-resubmit/🔣️.json";

type Operation = { id: string; path: string; value: string; deps?: string[] };
type Expectation = { outcome: "accepted" | "conflict" | "unseen-dependency"; operations?: string[]; headSeq: number; commitSeq: number; headEditId: string };

class Refusal extends Error {
  constructor(readonly outcome: "conflict" | "unseen-dependency") {
    super(outcome);
  }
}

function open(): Database {
  const ledger = new Database(":memory:");
  ledger.run("CREATE TABLE operation (seq INTEGER PRIMARY KEY, id TEXT NOT NULL UNIQUE, content TEXT NOT NULL, commit_seq INTEGER NOT NULL)");
  return ledger;
}

function submit(ledger: Database, batch: Operation[]): string[] {
  return ledger.transaction(() => {
    const commit = (ledger.query("SELECT COALESCE(MAX(commit_seq), 0) + 1 AS next FROM operation").get() as { next: number }).next;
    const named = new Set<string>();
    return batch.map((operation) => {
      if (named.has(operation.id)) throw new Refusal("conflict");
      named.add(operation.id);
      const content = JSON.stringify([operation.path, operation.value, operation.deps ?? []]);
      const known = ledger.query("SELECT content FROM operation WHERE id = ?").get(operation.id) as { content: string } | null;
      if (known) {
        if (known.content !== content) throw new Refusal("conflict");
        return "already-applied";
      }
      for (const dependency of operation.deps ?? []) if (!ledger.query("SELECT 1 FROM operation WHERE id = ?").get(dependency)) throw new Refusal("unseen-dependency");
      ledger.query("INSERT INTO operation (id, content, commit_seq) VALUES (?, ?, ?)").run(operation.id, content, commit);
      return "applied";
    });
  })();
}

describe("batch resubmit oracle", () => {
  for (const scenario of fixture.cases) {
    test(scenario.name, () => {
      const ledger = open();
      for (const step of scenario.steps as { batch: Operation[]; expect: Expectation }[]) {
        let outcome: Expectation["outcome"] = "accepted";
        let operations: string[] | undefined;
        try {
          operations = submit(ledger, step.batch);
        } catch (error) {
          if (!(error instanceof Refusal)) throw error;
          outcome = error.outcome;
        }
        const head = ledger.query("SELECT COUNT(*) AS headSeq, COALESCE(MAX(commit_seq), 0) AS commitSeq FROM operation").get() as { headSeq: number; commitSeq: number };
        const last = ledger.query("SELECT id FROM operation ORDER BY seq DESC LIMIT 1").get() as { id: string };
        expect({ outcome, ...(operations && { operations }), ...head, headEditId: last.id }).toEqual(step.expect);
      }
    });
  }
});
