import * as React from "react";
import { render } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import { createShellScope, ShellScopeProvider } from "../../🐚️ShellScope/🟦️.tsx";
import { createMemoryStoragePort } from "../../../🔨️modules/🗄️storage-port/🟦️.ts";
import { ActionDropdown } from "../../⚡️ActionGroup/🟦️.tsx";
import { Toggle } from "../../🔀️Toggle/🟦️.tsx";
import { uiDataLabel } from "../../🎗️UiLabel/🟦️.tsx";
import { ButtonGroupItem } from "../../🔳️ButtonGroup/🟦️.tsx";
import { TreeItem } from "../🍃️item/🟦️.tsx";
import { ControlTree } from "../🕹️control-tree/🟦️.tsx";
import fixture from "./branch-controls.json";

for (const { locale, previous, next } of fixture.labels) {
  it.each(fixture.layouts)(`navigates branches in ${locale} property=$property sortable=$sortable`, async ({ property, sortable }) => {
    const user = userEvent.setup();
    const scope = createShellScope({ storage: createMemoryStoragePort(), initialLocale: locale as "en" | "de" });
    const onBranchChange = vi.fn();
    const view = render(<ShellScopeProvider scope={scope}>
      <TreeItem id="drawing" label="Drawing" layoutKind={property ? "property" : "default"} sortable={sortable} sortableId="drawing"
        activeBranchIndex={fixture.index} branchCount={fixture.branches} onBranchChange={onBranchChange}><span>Body</span></TreeItem>
    </ShellScopeProvider>);
    const nav = view.container.querySelector('[data-slot="tree-branch-nav"]');
    expect(nav?.hasAttribute("data-shared-border-cells")).toBe(true);
    expect(nav?.querySelectorAll("[data-shared-border-cell]")).toHaveLength(3);
    const disclosure = view.getByRole("button", { name: "Drawing" });
    const expanded = disclosure.getAttribute("aria-expanded");
    for (const name of [previous, next]) await user.click(view.getByRole("button", { name }));
    expect(onBranchChange.mock.calls.flat()).toEqual(fixture.moves);
    expect(disclosure.getAttribute("aria-expanded")).toBe(expanded);
    await user.click(disclosure);
    expect(disclosure.getAttribute("aria-expanded")).toBe(String(expanded !== "true"));
  });
}

it("preserves explicit form actions and defaults grouped editor buttons to ordinary presses", () => {
  const view = render(<form>
    <ButtonGroupItem icon="x" />
    <ButtonGroupItem icon="x" type="submit" />
    <ButtonGroupItem icon="x" type="reset" />
  </form>);
  expect(view.getAllByRole("button").map(button => button.getAttribute("type"))).toEqual(fixture.buttonTypes);
});

it("names control folder disclosures and exposes their state", async () => {
  const user = userEvent.setup();
  const view = render(<ControlTree controls={[{ path: "Canvas/Color", controlKind: "text", value: "", onChange: vi.fn() }]} renderControl={() => <span>Color</span>} />);
  const button = view.getByRole("button", { name: "Canvas" });
  expect(button.getAttribute("type")).toBe("button");
  const expanded = button.getAttribute("aria-expanded");
  await user.click(button);
  expect(button.getAttribute("aria-expanded")).toBe(String(expanded !== "true"));
});

it.each(["action", "toggle"])("keeps %s dropdown choices independent of surrounding forms", async kind => {
  const user = userEvent.setup();
  const scope = createShellScope({ storage: createMemoryStoragePort(), initialLocale: "en" });
  scope.rootRef.current = document.body;
  scope.portalLayerRef.current = document.body;
  const choose = vi.fn();
  const view = render(<ShellScopeProvider scope={scope}><form>
    {kind === "action"
      ? <ActionDropdown id="choice" value="a" onValueChange={choose} options={[{ value: "b", icon: "x", label: uiDataLabel("Alternative") }]} />
      : <Toggle id="toggle" dropdownId="choice" kind="dropdown" onValueChange={choose} items={[{ value: "a", icon: "x" }, { value: "b", icon: "x", text: "Alternative" }]} />}
  </form></ShellScopeProvider>);
  await user.click(view.container.querySelector<HTMLButtonElement>("button#choice")!);
  const option = await view.findByRole("button", { name: "Alternative" });
  expect(option.getAttribute("type")).toBe("button");
  await user.click(option);
  expect(choose).toHaveBeenCalledWith("b");
});
