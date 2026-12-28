import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { createTsCloseEndpointV1 } from "../🟦️.ts";
import fixture from "./🔣️.json" with { type: "json" };

for (const row of fixture.cases) test(`close preparation: ${row.status}`, async () => {
  const request = fixture.owner;
  const owner = { client: request.clientInstanceId };
  let mounted = owner;
  const write = Promise.withResolvers<void>();
  const settling = Promise.withResolvers<void>();
  const persisted = Promise.withResolvers<boolean>();
  const posted = Promise.withResolvers<unknown>();
  const receipts: unknown[] = [];
  let started = 0;
  const endpoint = createTsCloseEndpointV1({
    lookup: (id, space) => id === request.documentId && space === request.spaceId ? mounted : undefined,
    client: state => state.client,
    settle: () => { settling.resolve(); return persisted.promise; },
    close: () => {},
    post: receipt => { receipts.push(receipt); posted.resolve(receipt); },
  });

  expect(endpoint.admit(owner, () => { started++; return write.promise; })).toBe(true);
  endpoint.prepare(request);
  expect(started).toBe(1);
  expect(endpoint.admit(owner, async () => { throw Error("Close should hold admission"); })).toBe(false);
  expect(receipts).toEqual([]);

  write.resolve();
  await settling.promise;
  if (row.replaced) mounted = { client: "client-b" };
  persisted.resolve(row.persisted);
  expect(await posted.promise).toEqual({ kind: "closeReceipt", ...request, status: row.status });
  expect(endpoint.admit(mounted, async () => undefined)).toBe(row.admitsAfter);
});

for (const row of [
  { name: "ready closes", ready: true, cancel: false, late: false, closed: true },
  { name: "cancel releases", ready: true, cancel: true, late: false, closed: false },
  { name: "late edit revokes readiness", ready: true, cancel: false, late: true, closed: false },
  { name: "failed settlement", ready: false, cancel: false, late: false, closed: false },
]) test(`close commitment ${row.name}`, async () => {
  const request = fixture.owner, owner = {client: request.clientInstanceId}, posted: string[] = [], events: string[] = [];
  const endpoint = createTsCloseEndpointV1({
    lookup: () => owner, client: state => state.client,
    settle: async () => row.ready, close: () => { events.push("closed"); },
    post: receipt => posted.push(receipt.status),
  });
  endpoint.prepare(request);
  for (let turn = 0; turn < 10 && posted.length === 0; turn++) await Promise.resolve();
  if (row.cancel) endpoint.cancel(request);
  if (row.late) {
    const edit = () => { events.push("edit"); };
    if (!endpoint.admit(owner, edit)) {endpoint.invalidate(owner); endpoint.admit(owner, edit);}
  }
  endpoint.commit(request);
  const db = new Database(":memory:");
  try {
    const {closed} = db.query("SELECT ?1 AND NOT ?2 AND NOT ?3 AS closed").get(Number(row.ready), Number(row.cancel), Number(row.late)) as {closed:number};
    expect(Boolean(closed)).toBe(row.closed);
    expect(events.includes("closed")).toBe(Boolean(closed));
    expect(posted.at(-1)).toBe(row.closed ? "closed" : "stale");
    if (row.late) expect(events).toContain("edit");
  } finally {db.close();}
});
