import { expect, test } from "vitest";
import Ajv from "ajv";
import vectors from "./history-owner-vectors.json";
import { historyActionVerbV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🌳️tree-windows/history-shortcuts.ts";

test("history actions require the right scope and version", () => {
  const valid = new Ajv().compile({ type: "array", items: { type: "object", required: ["name", "scope", "version", "expected"], properties: { name: { enum: ["undo", "redo"] }, scope: { type: "string" }, version: { type: "integer" }, expected: { enum: ["undo", "redo", null] } }, additionalProperties: false } });
  expect(valid(vectors)).toBe(true);
  for (const row of vectors) expect(historyActionVerbV1({ bindings: [{ trigger: "activate", action: { scope: row.scope, name: row.name, version: row.version } }] } as never, "history") ?? null).toBe(row.expected);
});
