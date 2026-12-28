import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { textEditorExplicitDraftAction } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/✏️TextEditor/✍️explicit-draft-state/🟦️.ts";

test("actual TextEditor Apply action does not attest its displayed revision", () => {
  const settings = { editAction: "setSnapshotValue", editArgument: "value", editArguments: { path: "/entities/15/args/2/value" }, publicationRevision: "42" } as Parameters<typeof textEditorExplicitDraftAction>[0];
  const action = textEditorExplicitDraftAction(settings, "changed");
  expect(action.args).toEqual({ path: "/entities/15/args/2/value", value: "changed" });
  expect(action.args).not.toHaveProperty("publicationRevision");
  const component = readFileSync(new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/✏️TextEditor/🟦️.tsx", import.meta.url), "utf8");
  expect(component).toContain("onAction({ ...textEditorExplicitDraftAction(explicitDraft, owner.value, owner.changes), controllerId: node.controllerId }");
});
