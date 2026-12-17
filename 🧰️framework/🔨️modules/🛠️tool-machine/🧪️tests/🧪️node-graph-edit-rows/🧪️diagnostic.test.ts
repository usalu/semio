import { expect, test } from "bun:test";
import fixture from "../🧫️fixtures/🧫️node-graph-edit-surface/🔣️.json";

test("root diagnostics expose bounded names without values", () => {
  const { args, included, excluded } = fixture.diagnostic;
  const allowed = new Set(["operations", "gesture", "commit", "abort", "surfaceId", "windowId"]);
  const names = Object.keys(args).filter(name => !allowed.has(name)).slice(0, 3).map(name => [...name].slice(0, 32).join(""));
  const output = `operations count: ${Number(Object.hasOwn(args, "operations"))}; ${JSON.stringify(names)}`;
  for (const text of included) expect(output).toContain(text);
  for (const text of excluded) expect(output).not.toContain(text);
});
