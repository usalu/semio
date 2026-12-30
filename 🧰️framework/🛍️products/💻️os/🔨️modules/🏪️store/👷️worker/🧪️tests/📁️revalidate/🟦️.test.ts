import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import { createTrackedFolderRevalidatorV1 } from "../../📁️folder/🧭️tracked-revalidation/🟦️.ts";
import { transferTrackedLegacySendsV1 } from "../../📬️tracked-legacy-send/🟦️.ts";
import { artifacts, type ArtifactState } from "../../🧾️document-state/🟦️.ts";
import { DocumentBrowserActorReservation } from "../../🧷️actor-reservation/🟦️.ts";
import { ActorMutationBarrierV1 } from "../../🧷️actor-reservation/🛑️mutation-barrier/🟦️.ts";
import cases from "./cases.json";

function state(): ArtifactState {
  return { runtimeKey: cases.runtime, openClientInstanceId: cases.client, browserActorReservation: null, closed: false, docAbort: new AbortController() } as unknown as ArtifactState;
}

function actor(barrier: ActorMutationBarrierV1): DocumentBrowserActorReservation {
  const instance = Object.create(DocumentBrowserActorReservation.prototype);
  instance.hub = { session: { mutationBarrier: barrier } };
  return instance;
}

test("overlapping wakes admit one trailing read", async () => {
  const document = state(), db = new Database(":memory:"), gate = Promise.withResolvers<void>(), entered = Promise.withResolvers<void>();
  db.run("CREATE TABLE reads (id INTEGER)");
  artifacts.set(cases.runtime, document);
  try {
    const wake = createTrackedFolderRevalidatorV1(document, async () => {
      db.run("INSERT INTO reads VALUES (1)");
      entered.resolve();
      if ((db.query("SELECT count(*) AS n FROM reads").get() as { n: number }).n === 1) await gate.promise;
      return true;
    });
    const first = wake();
    await entered.promise;
    const queued = Array.from({ length: cases.overlappingNotices }, () => wake());
    expect((db.query("SELECT count(*) AS n FROM reads").get() as { n: number }).n).toBe(1);
    gate.resolve();
    await Promise.all([first, ...queued]);
    expect((db.query("SELECT count(*) AS n FROM reads").get() as { n: number }).n).toBe(cases.expectedReads);
  } finally { gate.resolve(); artifacts.delete(cases.runtime); db.close(); }
});

for (const example of cases.confirmations) test(`detached read transfers ${example.name} to the exact actor`, async () => {
  const document = state(), db = new Database(":memory:"), gate = Promise.withResolvers<boolean>();
  db.run("CREATE TABLE pending (id INTEGER)");
  artifacts.set(cases.runtime, document);
  try {
    const wake = createTrackedFolderRevalidatorV1(document, async () => {
      db.run("INSERT INTO pending VALUES (1)");
      const result = await gate.promise;
      db.run("DELETE FROM pending");
      return result;
    });
    const read = wake();
    const barrier = new ActorMutationBarrierV1(8), instance = actor(barrier);
    (document as { browserActorReservation: DocumentBrowserActorReservation | null }).browserActorReservation = instance;
    transferTrackedLegacySendsV1(document, instance);
    const pause = barrier.pause()!, result = pause.wait(new AbortController().signal);
    let settled = false;
    void result.then(() => { settled = true; });
    await Promise.resolve();
    expect((db.query("SELECT count(*) AS n FROM pending").get() as { n: number }).n).toBe(1);
    expect(settled).toBe(false);
    if (example.replaceClient) (document as { openClientInstanceId: string }).openClientInstanceId = cases.otherClient;
    if (example.replaceActor) (document as { browserActorReservation: DocumentBrowserActorReservation | null }).browserActorReservation = actor(new ActorMutationBarrierV1(8));
    gate.resolve(example.read);
    await read;
    expect(await result).toBe(example.ready);
    expect((db.query("SELECT count(*) AS n FROM pending").get() as { n: number }).n).toBe(0);
    pause.release();
  } finally { gate.resolve(false); artifacts.delete(cases.runtime); db.close(); }
});
