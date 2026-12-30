import { expect, test } from "bun:test";
import Ajv from "ajv";
import schema from "./🧫️title-authority.schema.json";
import fixture from "./🧫️title-authority.json";
import { browserDocumentMountIsCurrentV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗨️dialog-origin/🛂️admission/📄️document/🟦️.ts";
import { presentPageTitleV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🏷️page-title/🟦️.ts";

test("title scenarios agree with current mount admission and page formatting", () => {
 const validate = new Ajv({ strict: false }).compile(schema);
 expect(validate(fixture), JSON.stringify(validate.errors)).toBe(true);
 for (const row of fixture.cases) {
  const h = row.head, r = row.receipt;
  const opening = { clientInstanceId: h.client, scope: {spaceId: h.space, documentId: h.scopeDocument}, instanceId: h.session };
  const retained = { ...opening, activationGeneration: h.activation, verifiedSurfaceId: h.verifiedSurface, revision: h.mountRevision };
  const receipt = { clientInstanceId: r.client, scope: {spaceId: r.space, documentId: r.document}, instanceId: r.instance, activationGeneration: r.activation, verifiedSurfaceId: r.verifiedSurface, revision: r.revision };
  expect(browserDocumentMountIsCurrentV1(opening, retained, receipt), row.id).toBe(row.expected.mount);
  const page = { title: "Note" } as Document;
  presentPageTitleV1(page, row.expected.name);
  expect(page.title, row.id).toBe(row.expected.page);
 }
});
