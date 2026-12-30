import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import Ajv from "ajv";
import { releaseBrowserRevision } from "./📦️release-browser-revision.mjs";

const ticket = new URL("./", import.meta.url);
const workspace = new URL("../../../../../../../", ticket);
const fixture = JSON.parse(readFileSync(new URL("./🧫️release-browser-dependencies.json", ticket), "utf8"));

test("release browser revision binds every static journey input", () => {
 const validate = new Ajv().compile({ type: "object", additionalProperties: false, required: ["version", "ticketFiles", "workspaceFiles"], properties: { version: { const: 1 }, ticketFiles: { type: "array", minItems: 1, uniqueItems: true, items: { type: "string", minLength: 1 } }, workspaceFiles: { type: "array", minItems: 1, uniqueItems: true, items: { type: "string", minLength: 1 } } } });
 assert.equal(validate(fixture), true);
 const base = releaseBrowserRevision();
 for (const [baseUrl, names] of [[ticket, fixture.ticketFiles], [workspace, fixture.workspaceFiles]]) for (const name of names) {
  const target = new URL(name, baseUrl).href;
  const changed = releaseBrowserRevision(path => { const bytes = readFileSync(path); return path.href === target ? Buffer.concat([bytes, Buffer.from("changed")]) : bytes; });
  assert.notEqual(changed, base, name);
 }
});
