/** 🧪️ A native archive size refusal preserves the document and its prior durable status. */
import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { DocumentArchiveFaultError } from "@semio-tech/framework/app-channel";
import { acceptArchiveSizeRefusalV1 } from "../🟦️.ts";
import fixture from "./📏️refusal.json";
import schema from "./📏️refusal.schema.json";

test("only a current typed size refusal marks this live folder unsaved", () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  const sql = new Database(":memory:");
  for (const row of fixture.cases) {
    const status = { persisted: true, pendingMutations: 0, remote: { kind: "detached" } } as const;
    const entry = { persistence: { writable: row.writable }, status, tooLarge: false };
    const sessions = new Map<string, typeof entry>([["active", row.current ? entry : { ...entry }]]);
    const updates: unknown[] = [], notices: string[] = [];
    const error = new DocumentArchiveFaultError("refused", { code: row.code } as never);
    const handled = acceptArchiveSizeRefusalV1(error, entry, "active", sessions, value => updates.push(value), () => notices.push("large"));
    const expected = sql.query("select ?1='plugin.document-load.too-large' as handled, ?1='plugin.document-load.too-large' and ?2 and ?3 as marked").get(row.code, row.current, row.writable) as { handled: number; marked: number };
    expect([handled, entry.tooLarge, !!expected.handled, !!expected.marked]).toEqual([row.handled, row.marked, row.handled, row.marked]);
    expect([status.persisted, updates.length, notices.length]).toEqual([true, row.marked ? 1 : 0, row.marked ? 1 : 0]);
    if (row.marked) expect(updates[0]).toMatchObject({ persisted: false, writeFailure: { code: "document-too-large" } });
  }
  sql.close();
});
