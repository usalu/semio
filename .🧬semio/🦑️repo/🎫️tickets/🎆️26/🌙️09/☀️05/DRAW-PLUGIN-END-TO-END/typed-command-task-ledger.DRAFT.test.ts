import { expect, test } from "bun:test";
import Ajv from "ajv";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import schema from "./typed-command-task-lifecycle.schema.json";
import corpus from "./typed-command-task-lifecycle.json";

const { createCommandTaskLedgerV1 } = await import(pathToFileURL(resolve(".cache/det/tree", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🏁️operation-settle/📋️command-tasks/🟦️.ts")).href);
const valid = new Ajv({ strict: true }).compile(schema);

test("neutral task lifecycle cases match the shared schema", () => {
  expect(valid(corpus), JSON.stringify(valid.errors)).toBe(true);
});

for (const law of corpus.cases) test(law.name, async () => {
  const ledger = createCommandTaskLedgerV1();
  const admitted = new Map<string, { owner: string; finish: () => void; progress: (completed: number, total: number | null) => void }>();
  const pending = new Map<string, PromiseWithResolvers<boolean>>();
  const cancelCalls: string[] = [];
  const retired = new Set<string>();
  let published = ledger.snapshot();
  let snapshots = 0;
  const unsubscribe = ledger.subscribe(() => {
    expect(ledger.snapshot()).not.toBe(published);
    published = ledger.snapshot();
    snapshots++;
  });
  for (const event of law.events) {
    const { owner, operation, generation } = event;
    const id = `${owner}#${operation}@${generation}`;
    switch (event.type) {
      case "start": {
        const handle = ledger.admit({ id, pluginId: "draw", title: "Export Drawing", startedAtMs: 1, current: () => !retired.has(owner), cancel: () => {
          cancelCalls.push(id);
          const called = Promise.withResolvers<boolean>();
          pending.set(id, called);
          return called.promise;
        } });
        if (handle) admitted.set(id, { owner, ...handle });
        break;
      }
      case "waiterTimedOut": {
        const before = snapshots;
        await Promise.resolve();
        expect(snapshots).toBe(before);
        break;
      }
      case "progress":
        if (event.completed !== undefined) admitted.get(id)?.progress(event.completed, event.total ?? null);
        break;
      case "cancel":
        void ledger.cancel(id);
        break;
      case "cancelRefused":
        pending.get(id)?.resolve(false);
        await Promise.resolve();
        break;
      case "terminal":
        admitted.get(id)?.finish();
        admitted.delete(id);
        break;
      case "ownerRetired":
        retired.add(owner);
        for (const [held, task] of admitted) {
          if (task.owner !== owner) continue;
          task.finish();
          admitted.delete(held);
        }
        break;
    }
  }
  expect(published.map(row => `${row.id}:${row.state}:${row.progress === null ? "-" : `${row.progress.completed}/${row.progress.total ?? "?"}`}`).sort()).toEqual(law.expected.tasks);
  expect(cancelCalls).toEqual(law.expected.cancelCalls);
  unsubscribe();
});
