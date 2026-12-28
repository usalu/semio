import { expect, test } from "bun:test";
import { uniqueProgramDocumentV1 } from "../document-owner.ts";
import fixture from "./🧫️fixtures/document-owner.json" with { type: "json" };

test("only a unique exact program instance owns a document scope", () => {
  const documents = fixture.documents.map(({pluginId, appId, instanceId, id}) => ({session: { pluginId, instanceId, app: { id: appId } }, id}));
  for (const row of fixture.cases) {
    const found = uniqueProgramDocumentV1(row.documents.map(index => documents[index]!), fixture.owner);
    expect(found?.id ?? null).toBe(row.expected);
  }
});
