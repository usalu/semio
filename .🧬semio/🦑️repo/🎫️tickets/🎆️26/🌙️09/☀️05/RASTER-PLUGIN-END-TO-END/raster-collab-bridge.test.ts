import { expect, test } from "bun:test";
import { resolve, relative } from "node:path";
import { realpathSync } from "node:fs";
import { resolveCollabTicketScenarioV1 } from "../../../../../../../🌎️hub/🧪️tests/🤝️dev-collaboration/🟦️.ts";

test("ticket scenario resolution confines executable input to the ticket tree", () => {
  const root = process.cwd();
  const entry = resolve(import.meta.dir, "raster-collab-entry.ts");
  expect(resolveCollabTicketScenarioV1(root, relative(root, entry))).toBe(realpathSync(entry));
  expect(() => resolveCollabTicketScenarioV1(root, "🌎️hub/🧪️tests/🤝️dev-collaboration/🟦️.ts")).toThrow();
  expect(() => resolveCollabTicketScenarioV1(root, resolve(import.meta.dir, "raster-two-client.fixture.json"))).toThrow();
  expect(() => resolveCollabTicketScenarioV1(root, "missing.ts")).toThrow();
});
