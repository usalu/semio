import { expect, mock, test } from "bun:test";
import { resolve } from "node:path";
import Ajv from "ajv";

mock.module("@semio-tech/framework", () => ({ retryWithJitteredBackoff: () => undefined }));
const os = "🧰️framework/🛍️products/💻️os/🔨️modules";
const root = `${os}/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗂️local-documents/🕰️changed-at`;
const { folderDocumentChangedAtV1, hostFolderTimestampRouteV1 } = await import(resolve(`${root}/🟦️.ts`));
const { installStaticRoutesV1 } = await import(resolve(`${os}/🧑‍💻dev/🚚️distribution/🌐️static-site/🛰️routes/🟦️.ts`));
const { BROWSER_DOCUMENT_FORMAT, browserFolderV1 } = await import(resolve(`${os}/🏪️store/👷️worker/📁️folder/🌐️browser/🟦️.ts`));
const fixture = await Bun.file(`${root}/🧫️fixtures/🔣️.json`).json();

function installedScope(documentStorage?: "application"): typeof globalThis {
  const scope = { location: new URL("https://cad.example.invalid"), fetch: mock(async () => new Response(null, { status: 501 })) } as unknown as typeof globalThis;
  if (documentStorage) installStaticRoutesV1({ version: 1, files: [], entries: [], documentStorage }, scope);
  return scope;
}

const fixtureSchema = new Ajv().compile({
  type: "array", minItems: 5, items: {
    type: "object", additionalProperties: false,
    required: ["name", "path", "expectedAt", "requests", "browserReads"],
    properties: {
      name: { type: "string", minLength: 1 }, path: { type: "string", pattern: "^/" },
      documentStorage: { const: "application" }, expectedAt: { type: ["integer", "null"] },
      requests: { type: "integer", minimum: 0, maximum: 1 }, browserReads: { type: "integer", minimum: 0, maximum: 1 },
    },
  },
});
test("neutral fixture has a consistent timestamp lookup contract", () => expect(fixtureSchema(fixture)).toBe(true));

for (const row of fixture) {
  test(row.name, async () => {
    const network = mock(async (url, init) => {
      const address = new URL(String(url), "https://cad.example.invalid");
      expect(address.pathname).toBe("/semio-backbone");
      expect(address.searchParams.get("uri")).toBe(`folder://${row.path}`);
      expect(address.searchParams.get("documentId")).toBe("fixture-document");
      expect(init?.method).toBe("HEAD");
      return new Response(null, { headers: { "x-semio-changed-at-ms": "91000" } });
    });
    const browserChangedAt = mock(async (key) => {
      expect(key).toBe(`${row.path}\nfixture-document`);
      return row.path.endsWith("/documents") ? 52000 : null;
    });
    const result = await folderDocumentChangedAtV1(row.path, "fixture-document", new AbortController().signal, {
      hostFolderRoutes: hostFolderTimestampRouteV1(installedScope(row.documentStorage)), browserChangedAt, fetch: network,
    });
    expect(result).toBe(row.expectedAt);
    expect(network).toHaveBeenCalledTimes(row.requests);
    expect(browserChangedAt).toHaveBeenCalledTimes(row.browserReads);
  });
}


test("the browser timestamp only reads the durable head of the same supported archive", async () => {
  const key = "/@browser/os/documents\nfixture-document";
  let head = { key, path: "/@browser/os/documents", documentId: "fixture-document", format: BROWSER_DOCUMENT_FORMAT, bytes: 42, savedAtMs: 52_000 };
  const archive = mock(async () => undefined);
  const readHead = mock(async (id) => id === key ? head : undefined);
  const uncalled = async () => { throw Error("storage mutation during timestamp lookup"); };
  const store = browserFolderV1({
    records: { head: readHead, heads: uncalled, archive, commit: uncalled, remove: uncalled, removeIfUnchanged: uncalled, append: uncalled, events: uncalled },
    now: () => 99_000, locks: undefined, channel: { post: () => {}, listen: () => () => {} },
  });
  expect(await store.changedAt(key)).toBe(52_000);
  expect(await store.changedAt("wrong")).toBeNull();
  head = { ...head, format: BROWSER_DOCUMENT_FORMAT + 1 };
  expect(await store.changedAt(key)).toBeNull();
  expect(archive).not.toHaveBeenCalled();
  expect(readHead).toHaveBeenCalledTimes(3);
});

test("a split asset route install does not suppress the generic folder route", () => {
  const scope = installedScope();
  installStaticRoutesV1({ version: 1, files: [], entries: [] }, scope);
  expect(hostFolderTimestampRouteV1(scope)).toBe(true);
});
