import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import schema from "./handoff.schema.json";
import fixture from "./handoff.json";
import { createOperationDocumentLoadsV1 } from "../🟦️.ts";

test("operation handoff stays observable until its exact owner settles", async () => {
  expect(new Ajv({ strict: true }).validate(schema, fixture)).toBe(true);
  const db = new Database(":memory:");
  db.run("CREATE TABLE state(visible INTEGER, cancelling INTEGER)"); db.run("INSERT INTO state VALUES(0,0)");
  const loads = createOperationDocumentLoadsV1(); let updates = 0;
  const unsubscribe = loads.subscribe(() => updates++);
  const token = { instanceId: fixture.instance, operation: BigInt(fixture.operation), generation: BigInt(fixture.generation) };
  const owner = loads.begin(fixture.plugin, token, () => true)!;
  for (const event of fixture.events) {
    if (event.kind === "begin") db.run("UPDATE state SET visible=1,cancelling=0");
    if (event.kind === "cancel") { void loads.cancel(fixture.plugin, token, () => true); db.run("UPDATE state SET cancelling=1"); }
    if (event.kind === "finish") { owner.finish(false); db.run("UPDATE state SET visible=0,cancelling=0"); }
    const oracle = db.query("SELECT visible,cancelling FROM state").get() as {visible:number,cancelling:number};
    const rows = loads.snapshot();
    expect(rows.length).toBe(oracle.visible);
    expect(Number(rows[0]?.cancelling ?? false)).toBe(oracle.cancelling);
  }
  expect(owner.signal.aborted).toBe(true); expect(updates).toBe(3); unsubscribe(); db.close();
});


test("foreign and completed operation identities never cancel the retained archive", async () => {
  const loads = createOperationDocumentLoadsV1();
  const token = { instanceId: 1, operation: 9n, generation: 3n };
  const owner = loads.begin("plugin", token, () => true, "Document")!;
  owner.progress(3, 10);
  expect(loads.snapshot()[0]).toMatchObject({ label: "Document", completed: 3, total: 10, cancelling: false });
  expect(await loads.cancel("plugin", { ...token, generation: 4n })).toBeUndefined();
  expect(owner.signal.aborted).toBe(false);
  owner.markCancelling();
  expect(loads.snapshot()[0]?.cancelling).toBe(true);
  owner.finish(true);
  expect(await loads.cancel("plugin", token)).toBe("committed");
  expect(loads.snapshot()).toEqual([]);
});
