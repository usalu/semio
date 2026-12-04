/** 🧭 Checks real Process shared-opening bindings before attempting two-client browser acceptance. */
import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { dirname, join, parse } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

let root = dirname(fileURLToPath(import.meta.url));
while (!existsSync(join(root, "✏️s", "🔌️plugins", "🏭️process"))) {
  const parent = dirname(root);
  if (parent === root || root === parse(root).root) throw new Error("repository root not found");
  root = parent;
}
const opening = await import(pathToFileURL(join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧭️opening/🟦️.ts")).href);
const { documentRuntimeKeyV1 } = await import("@semio-tech/framework/backbone");
const args = Object.fromEntries(process.argv.slice(2).map((value) => {
  const match = /^--([^=]+)=(.+)$/u.exec(value);
  if (!match) throw new Error("arguments must use --name=value");
  return [match[1], match[2]];
}));
const hub = new URL(args.hub ?? process.env.VITE_S_HUB_URL ?? "");
assert.ok(["http:", "https:"].includes(hub.protocol));
assert.equal(hub.username + hub.password, "", "credentials belong in the authenticated session, never the URL");
const spaceId = args.space, documentId = args.document;
assert.ok(spaceId && documentId, "supply --space and --document for an existing shared artifact");
const surface = "s.process.process3d@1/*#editor", schema = "process.3d";
const registered = JSON.parse(readFileSync(join(root, "🌎️hub/🧩️compositions/🏭️process/🧪️tests/🧫️fixtures/registration.json"), "utf8"));
const genesis = JSON.parse(readFileSync(join(root, "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🔨️modules/🏠️host/🧰️owned/🌱️genesis/🧪️tests/🔣️.json"), "utf8"));
assert.ok(registered.apps.some((app) => app.id === surface && app.role === "editor" && app.originalFactory));
assert.ok(registered.capabilities.some((capability) => capability.artifact === "document" && capability.rights === "write"));
assert.equal(genesis.schema, schema);
const ref = { spaceId, documentId, schema }, context = { identity: { hubBaseUrl: hub.href.replace(/\/$/u, "") }, surface };
const binding = opening.resolveDocumentOpeningBindings(ref, context);
const second = opening.resolveDocumentOpeningBindings(ref, context);
assert.deepEqual(binding, second);
assert.deepEqual(binding, [{ kind: "hub", dataClass: "persistedShared", baseUrl: context.identity.hubBaseUrl, spaceId, requestedSurfaceId: surface }]);
const key = (scope) => documentRuntimeKeyV1({ kind: "hub", dataClass: "persistedShared", ...scope });
const runtimeKey = key({ spaceId, documentId });
assert.equal(runtimeKey, key({ spaceId, documentId }));
assert.notEqual(runtimeKey, key({ spaceId, documentId: documentId + "-other" }));
assert.notEqual(runtimeKey, key({ spaceId: spaceId + "-other", documentId }));
assert.throws(() => opening.resolveDocumentOpeningBindings(ref, { identity: null, surface }), /opening.identity-required/);
assert.throws(() => opening.resolveDocumentOpeningBindings(ref, { identity: context.identity }), /opening.surface-required/);
console.log(JSON.stringify({ kind: "binding-preflight", hub: context.identity.hubBaseUrl, spaceId, documentId, schema, surface, runtimeKey, verified: ["registration-fixture-editor", "registration-fixture-write", "shared-opening-binding", "scope-key-isolation"], unverified: ["hub-authentication", "document-existence", "installed-component", "two-live-clients", "committed-edit-delivery"] }, null, 2));
