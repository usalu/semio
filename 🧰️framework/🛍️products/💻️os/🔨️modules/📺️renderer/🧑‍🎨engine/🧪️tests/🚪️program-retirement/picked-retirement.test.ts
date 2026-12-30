import { readFileSync } from "node:fs";
import { DatabaseSync } from "node:sqlite";
import { expect, it } from "vitest";
import expected from "./picked-retirement.json";
it("waits only after the picked-file task is tracked, with its cancellation signal", () => {
  const source = readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx", "utf8");
  const select = source.slice(source.indexOf("select: async () => {"), source.indexOf("claim: () => beginDocumentTransferV1"));
  const route = source.slice(source.indexOf("route: async (picked, signal) => {"), source.indexOf("resolveOwner: async (route, picked, task) => {"));
  const actual = { selectionWait: select.includes("await settleProgramRetirements("), routeUsesTaskSignal: route.includes("await settleProgramRetirements(signal)") };
  using db = new DatabaseSync(":memory:");
  const oracle = db.prepare("select 0 as selectionWait, 1 as routeUsesTaskSignal").get() as { selectionWait: number; routeUsesTaskSignal: number };
  expect(actual).toEqual({ selectionWait: Boolean(oracle.selectionWait), routeUsesTaskSignal: Boolean(oracle.routeUsesTaskSignal) });
  expect(actual).toEqual(expected);
});
