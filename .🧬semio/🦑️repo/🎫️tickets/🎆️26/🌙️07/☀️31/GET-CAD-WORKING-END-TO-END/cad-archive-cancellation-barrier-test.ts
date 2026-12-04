/** 🧪️ Runs the poll-fixture contract against the actual transfer module and an independent SQLite model. */

import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
import Ajv from "ajv";
import { installArchiveCancellationProbe, instrumentArchivePollingModule } from "./cad-archive-cancellation-barrier.ts";
import fixture from "./cad-archive-cancellation-barrier.json";
import schema from "./cad-archive-cancellation-barrier.schema.json";

test("the archive poll hold binds to exactly one live operation and task signal", async () => {
  expect(new Ajv({ strict: true }).validate(schema, fixture)).toBe(true);
  const sqlite = new Database(":memory:");
  Object.defineProperty(globalThis, "window", { value: globalThis, configurable: true });
  try {
    for (const row of fixture.cases) {
      const expected = sqlite.query(`
        select ?1 in ('pending','running') held,
               ?1 in ('pending','running') and ?2 in ('ready','cancelled','fault') and ?3='owner' terminal
      `).get(row.initial, row.answer, row.relation) as { held: number; terminal: number };
      expect({ held: Boolean(expected.held), terminal: Boolean(expected.terminal) }).toEqual({ held: row.held, terminal: row.terminal });
      installArchiveCancellationProbe();
      const probe = window.__cadArchiveCancellationProbe;
      const task = new AbortController();
      const other = new AbortController();
      probe.arm();
      const hold = probe.wait(task.signal, { operation: 17, state: row.initial }, 5);
      expect(Boolean(hold)).toBe(row.held);
      if (hold) {
        let released = false;
        const ended = hold.then(() => { released = true; });
        other.abort();
        await Promise.resolve();
        expect(released).toBe(false);
        expect(probe.snapshot().aborted).toBe(false);
        task.abort();
        await ended;
        expect(probe.snapshot().aborted).toBe(true);
      }
      probe.observe(row.relation === "other-signal" ? other.signal : task.signal, {
        operation: row.relation === "other-operation" ? 18 : 17,
        state: row.answer,
      }, row.relation === "other-instance" ? 6 : 5);
      expect(Boolean(probe.snapshot().terminal)).toBe(row.terminal);
      probe.finish(other.signal, row.answer, 5);
      expect(probe.snapshot().outcome).toBeNull();
      probe.finish(task.signal, row.answer, 6);
      expect(probe.snapshot().outcome).toBeNull();
      probe.read(-1);
      expect(probe.snapshot().reads).toBe(0);
      probe.read(5);
      expect(probe.snapshot()).toMatchObject({ reads: 1, readInstance: 5 });
      probe.finish(task.signal, row.answer, 5);
      expect(probe.snapshot().outcome).toBe(row.terminal ? row.answer : null);
    }
  } finally {
    Reflect.deleteProperty(globalThis, "window");
    sqlite.close();
  }
});

test("instrumentation changes only the status observation and next-poll delay of the actual transfer", async () => {
  const path = "🧰️framework/🔨️modules/🧾️app-channel/🧳️archive-transfer/🟦️.ts";
  const source = await readFile(path, "utf8");
  const transform = new Bun.Transpiler({ loader: "ts" });
  for (const input of [source, transform.transformSync(source)]) {
    const changed = instrumentArchivePollingModule(input);
    expect(changed).toContain("__cadArchiveCancellationProbe?.observe(signal, answer.status, this.ledger.instanceId)");
    expect(changed).toContain("__cadArchiveCancellationProbe?.wait(signal, answer.status, this.ledger.instanceId) ?? nextArchivePollTurnV1()");
    expect(changed).toContain("__cadArchiveCancellationProbe?.finish(signal, step.outcome.kind, this.ledger.instanceId)");
    expect(changed).toContain("__cadArchiveCancellationProbe?.read(this.ledger.instanceId)");
    expect(changed).toContain("await this.ledger.send(step.command);");
    expect(() => instrumentArchivePollingModule(changed)).toThrow("requires one");
  }
  expect(() => instrumentArchivePollingModule("export class ArchiveTransfer {}")).toThrow("requires one");
});
