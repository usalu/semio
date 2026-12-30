import { actionSemanticsForKind } from "@semio-tech/framework";
import { expect, it, vi } from "vitest";
import { buildCommandCategoryTree, type ResolvedCommand } from "../../🧱️elements/🛠️ShellHelpers/🎛️command-registry/🟦️.tsx";
import cases from "./🔣️opening.json" with { type: "json" };

it.each(cases)("makes Execute available only when the document is ready: $reason", ({ reason, disabled }) => {
  const command: ResolvedCommand = {
    address: { owner: "os", commandId: "fixture" },
    definition: { id: "fixture", label: "Export", category: "transfer", args: [{ id: "scale", label: "Scale", schema: { kind: "number" }, required: false }], iconId: "wrench", semantics: actionSemanticsForKind("shell"), kind: "shell", keybindings: [], inPalette: true },
  };
  const run = vi.fn();
  const action = buildCommandCategoryTree([command], null, {}, run, vi.fn(), vi.fn(), vi.fn(), () => reason ?? undefined).sections[0]!.actions![0]!;
  if (action.kind === "checkbox") throw new Error("Expected a command button");
  expect(action.disabled).toBe(disabled);
  expect(action.reason).toBe(reason ?? undefined);
  action.onClick();
  expect(run).toHaveBeenCalledTimes(disabled ? 0 : 1);
});
