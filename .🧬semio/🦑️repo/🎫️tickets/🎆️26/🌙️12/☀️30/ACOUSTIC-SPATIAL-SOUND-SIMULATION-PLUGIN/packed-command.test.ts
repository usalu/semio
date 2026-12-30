import assert from "node:assert/strict";
import { test } from "bun:test";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import Ajv from "ajv";

const root = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed";
const protocol = await import(pathToFileURL(resolve(root, "📨️protocol/🟦️.ts")).href);
const schema = await Bun.file(resolve(root, "🧬️schema/🔣️.json")).json();
const validate = new Ajv().compile(schema.$defs.PackedDeferredLoadCommand);
const good = { kind: "deferred-load-command", operationId: "room-1", attempt: 0, action: "retry" };

test("the module and serialized worker guard agree with the command schema", () => {
  const guard = protocol.isPackedDeferredLoadCommand;
  assert.equal(typeof guard, "function");
  const workerGuard = new Function("return (" + guard.toString() + ")")();
  const candidates = [
    null, [], {}, good,
    { ...good, action: "cancel", attempt: Number.MAX_SAFE_INTEGER },
    { ...good, attempt: Number.MAX_SAFE_INTEGER + 1 },
    { ...good, attempt: -1 }, { ...good, attempt: 2.5 },
    { ...good, attempt: "1" }, { ...good, action: "resume" },
    { ...good, kind: "other" }, { ...good, extra: true },
    { ...good, operationId: "" }, { ...good, operationId: "a".repeat(129) },
    { ...good, operationId: "🎧".repeat(128) },
    { ...good, operationId: "🎧".repeat(129) },
    { kind: good.kind, operationId: good.operationId, attempt: good.attempt },
  ];
  for (const candidate of candidates) {
    const expected = validate(candidate);
    assert.equal(guard(candidate), expected, JSON.stringify(candidate));
    assert.equal(workerGuard(candidate), expected, JSON.stringify(candidate));
  }
});
