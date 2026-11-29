/** 🧭️ The space index touch hands the program a resolved view context, like every other command crossing. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";

const source = readFileSync(new URL("../🔶️host-mode/🟦️.tsx", import.meta.url), "utf8");

test("touchArtifact crosses with the resolved target view state", () => {
  expect(source.includes("plugin.handleCommand(targetSession.instanceId, wire, resolvedTargetViewState(targetSession))")).toBe(true);
  expect(source.includes("wire, targetSession.viewState)")).toBe(false);
});

test("the touch callback depends on the resolver", () => {
  expect(source.includes("[currentDocumentId, currentDocumentRuntimeKey, resolvedTargetViewState, retireDocumentAttachment]")).toBe(true);
});
