import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
import Ajv from "ajv";

test("Editor host action vectors have independently validated outcomes", () => {
  const read = (name: string) => JSON.parse(readFileSync(new URL(name, import.meta.url), "utf8"));
  const vectors = read("host-actions.json");
  expect(new Ajv({ strict: true, allowUnionTypes: true }).compile(read("host-actions.schema.json"))(vectors)).toBe(true);
  expect(vectors.events).toEqual([
    { kind: "blur", fault: null },
    { kind: "captureLost", fault: null },
    { kind: "retiring", fault: null },
    { kind: "unknown", fault: "hostEvent.invalid" },
  ]);
  expect(vectors.note).toEqual({ commandId: "shell.panelToggle", label: { en: "Toggle panel", de: "Panel umschalten" } });
});
