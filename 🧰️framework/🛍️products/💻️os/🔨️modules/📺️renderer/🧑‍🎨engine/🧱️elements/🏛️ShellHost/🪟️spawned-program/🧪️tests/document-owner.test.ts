import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { resolveRuntimeKeyV1 } from "../../🗄️shell-uri-documents/🔑️runtime-key/🟦️.ts";
import routes from "../../../🐚️Shell/🧪️tests/🧫️fixtures/🎯️spawned-document-routing/🔣️.json" with { type: "json" };
import library from "./🧫️fixtures/library-attachment.json" with { type: "json" };
import { programOwnsDocumentV1, uniqueProgramDocumentV1, uniqueLibraryAttachmentV1 } from "../document-owner.ts";
import fixture from "./🧫️fixtures/document-owner.json" with { type: "json" };

test("only a unique exact program instance owns a document scope", () => {
  const documents = fixture.documents.map(({pluginId, appId, instanceId, id}) => ({session: { pluginId, instanceId, app: { id: appId } }, id}));
  using db = new Database(":memory:");
  const owner = db.query(`
    SELECT CASE WHEN count(*) = 1 THEN min(json_extract(value, '$.id')) END AS id
    FROM json_each(?1)
    WHERE json_extract(value, '$.pluginId') = ?2 AND json_extract(value, '$.appId') = ?3 AND json_extract(value, '$.instanceId') = ?4
  `);
  for (const row of fixture.cases) {
    const rows = row.documents.map(index => fixture.documents[index]!);
    expect(owner.get(JSON.stringify(rows), fixture.owner.pluginId, fixture.owner.appId, fixture.owner.instanceId)).toEqual({ id: row.expected });
    const entries = row.documents.map(index => [documents[index]!.id, { ...documents[index]!, documentId: documents[index]!.id }] as const);
    expect(resolveRuntimeKeyV1(entries, fixture.owner)).toBe(row.expected);
    const found = uniqueProgramDocumentV1(row.documents.map(index => documents[index]!), fixture.owner);
    expect(found?.id ?? null).toBe(row.expected);
  }
});

test("only primary program windows share the host history", () => {
  using db = new Database(":memory:");
  const matches = db.query<{ matched: number }, [string, string]>(`
    SELECT (?1 ->> 'pluginId', ?1 ->> 'appId', ?1 ->> 'instanceId') =
           (?2 ->> 'pluginId', ?2 ->> 'appId', ?2 ->> 'instanceId') AS matched
  `);
  for (const row of routes.cases) {
    if (!row.ownerPath) continue;
    const owner = row.ownerPath === "/host" ? routes.host : routes.spawned;
    const selected = row.sharedApp ? { ...routes.host, instanceId: owner.instanceId } : owner;
    for (const appId of [selected.appId, selected.appId + ".foreign"]) {
      const expected = row.ownerPath === "/host" && appId === selected.appId;
      const session = { pluginId: selected.pluginId, instanceId: selected.instanceId, app: { id: appId } };
      expect(programOwnsDocumentV1(routes.host, { session }), row.id).toBe(expected);
      expect(matches.get(JSON.stringify(routes.host), JSON.stringify({ ...selected, appId }))?.matched, row.id).toBe(Number(expected));
    }
  }
});

test("a library picture selects one browser key on its own app", () => {
  using db = new Database(":memory:");
  const lookup = db.query(`
    SELECT CASE WHEN count(*) = 1 THEN min(value ->> 'index') END AS result FROM json_each(?1)
    WHERE value ->> 'app' = ?2 AND value ->> 'library' IS NOT NULL AND (?3 IS NULL OR value ->> 'library' = ?3)
  `);
  for (const row of library.cases) {
    const rows = row.rows.map(index => ({ ...library.rows[index]!, index }));
    const entries = rows.map(({ index, app, library: key }) => [String(index), {
      session: { ...library.owner, app: { id: app } },
      persistenceBindings: key === null ? [{ kind: "folder" }] : [{ kind: "browser", key }],
    }] as const);
    expect(lookup.get(JSON.stringify(rows), library.owner.appId, row.key)).toEqual({ result: row.index });
    expect(uniqueLibraryAttachmentV1(entries, library.owner, row.key)?.[0] ?? null).toBe(row.index === null ? null : String(row.index));
  }
});
