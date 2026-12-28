import { expect, test } from "bun:test";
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
