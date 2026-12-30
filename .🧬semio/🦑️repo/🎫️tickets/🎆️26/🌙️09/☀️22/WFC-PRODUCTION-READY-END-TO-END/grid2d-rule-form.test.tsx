import { afterEach, expect, test, vi } from "vitest";
import { createElement, useState } from "react";
import { cleanup, fireEvent, render, waitFor } from "@semio-tech/ui-react/test";
import { createShellScope, ShellScopeProvider } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🐚️ShellScope/🟦️.tsx";
import { createMemoryStoragePort } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🔨️modules/🗄️storage-port/🟦️.ts";
import { WindowActionPane } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🪟️window-panes/🟦️.tsx";
import { ArgumentOptionsContext } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🪟️window-panes/📝️staged-args/🗂️picks/🟦️.ts";
import { actionStageKey } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🗃️state-shapes/🟦️.ts";

afterEach(cleanup);
test.each([{ names: ["Beta", "Alpha"], expected: { tileAId: "beta", tileBId: "alpha" } }, { names: ["Beta"], expected: { tileAId: "beta" } }])("staged rule edit preserves keep defaults and selected endpoints", async ({ names, expected }) => {
  const options = vi.fn(async () => [{ id: "alpha", name: "Alpha" }, { id: "beta", name: "Beta" }]);
  const submit = vi.fn();
  const ref = (id: string, label: string) => ({ id, label, required: false, schema: { kind: "reference", kinds: ["wfc-grid2d-tile"], many: false } });
  const action = { id: "change-rule", label: "Change rule", kind: "command", inPalette: true, args: [
    { id: "id", label: "Rule", required: true, schema: { kind: "string", options: [] } },
    ref("tileAId", "Tile A"), ref("tileBId", "Tile B"),
    { id: "direction", label: "Direction", required: true, default: "keep", schema: { kind: "string", options: [{ value: "keep", label: "Keep direction" }, { value: "LEFT", label: "West" }, { value: "RIGHT", label: "East" }] } },
    { id: "allowed", label: "Permission", required: true, default: "keep", schema: { kind: "string", options: [{ value: "keep", label: "Keep permission" }, { value: "allow", label: "Allow" }, { value: "forbid", label: "Forbid" }] } },
  ] } as any;
  function Harness() {
    const [expanded, setExpanded] = useState<string | null>(null);
    const [staged, setStaged] = useState<Record<string, unknown>>({ id: "rule-1" });
    return createElement(ArgumentOptionsContext.Provider, { value: { options, selection: () => [] } }, createElement(WindowActionPane, {
      windowId: "grid", controllerId: "grid-controller", actions: [action], expandedActionId: expanded,
      stagedArgsByKey: { [actionStageKey("grid", "change-rule")]: staged }, disabled: false,
      onExpandedChange: setExpanded, onStageArg: (_action: string, id: string, value: unknown) => setStaged(current => ({ ...current, [id]: value })),
      onResetArgs: () => setStaged({}), onExecute: submit,
    }));
  }
  const scope = createShellScope({ storage: createMemoryStoragePort(), initialLocale: "en" });
  const view = render(createElement(ShellScopeProvider, { scope }, createElement(Harness)));
  fireEvent.click(view.getByText("Change rule…"));
  await waitFor(() => expect(options).toHaveBeenCalledTimes(2));
  await waitFor(() => expect(view.container.querySelectorAll("[data-staged-options]").length).toBe(2));
  expect(options).toHaveBeenCalledWith(["wfc-grid2d-tile"], expect.any(AbortSignal));
  const fields = view.container.querySelectorAll("[data-staged-reference]");
  expect(fields.length).toBe(2);
  for (const [index, tile] of names.entries()) {
    const field = fields[index]!;
    fireEvent.click((field as HTMLElement).querySelector("[role=combobox]")!);
    await waitFor(() => expect(view.getByRole("option", { name: tile })).toBeTruthy());
    expect([...document.querySelectorAll("[role=option]")].map(node => node.textContent)).not.toContain("Missing");
    fireEvent.click(view.getByRole("option", { name: tile }));
  }
  expect(submit).not.toHaveBeenCalled();
  fireEvent.click(view.getByRole("button", { name: "Execute" }));
  expect(submit).toHaveBeenCalledTimes(1);
  if (names.length === 1) expect(submit.mock.calls[0][0].args.tileBId).toBeUndefined();
  expect(submit.mock.calls[0][0]).toMatchObject({ controllerId: "grid-controller", action: "change-rule", args: { id: "rule-1", ...expected, direction: "keep", allowed: "keep" } });
});
