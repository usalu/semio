/** 🔗️ Checks which owner changes keep the same document, with SQLite as the second implementation. */
import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import { localDocumentAttachedV1, localDocumentOwnerIdentityForSessionV1 } from "../🟦️.ts";
import fixture from "./🔣️.json";

test("only the first attachment of a session goes on as the same document", () => {
  const database = new Database(":memory:");
  const identity = (row: { session: number; runtimeKey?: string }) => localDocumentOwnerIdentityForSessionV1({ pluginId: "p", appId: "a", sessionInstanceId: row.session }, row.runtimeKey === undefined ? undefined : { runtimeKey: row.runtimeKey, clientInstanceId: "c" });
  for (const row of fixture.cases) {
    const second = database.query("select ?1 ->> '$.previous.runtimeKey' is null and ?1 ->> '$.next.runtimeKey' is not null and ?1 ->> '$.previous.session' = ?1 ->> '$.next.session' as attached").get(JSON.stringify(row)) as { attached: number };
    expect([row.name, localDocumentAttachedV1(identity(row.previous), identity(row.next)), second.attached === 1]).toEqual([row.name, row.attached, row.attached]);
  }
});
