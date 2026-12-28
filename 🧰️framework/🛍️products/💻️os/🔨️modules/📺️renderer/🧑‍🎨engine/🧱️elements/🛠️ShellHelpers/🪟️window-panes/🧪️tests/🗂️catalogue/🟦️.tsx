/** 🗂️ A catalogue row is read with every optional field sent as null, as the guest may serialize it. */
// @vitest-environment jsdom
import { treeDataActivation } from "@semio-tech/ui-react";
import { describe, expect, it, vi } from "vitest";
import { render, fireEvent, cleanup } from "@testing-library/react";
import { afterEach } from "vitest";
import fixture from "./rail.json";
import { windowActionPaneNode, buildWindowCatalogueTree } from "../../🟦️.tsx";

const row = { kind: "toggle", id: "catalogue.box", label: "Box", text: null, iconId: null, pressed: null, onChange: { controllerId: "cad", action: "start" } };
const groups = [{ kind: "group", id: "draw", label: "Draw", children: [row] }] as unknown as Parameters<typeof buildWindowCatalogueTree>[0];

describe("window catalogue rows", () => {
  it("accepts null chord, icon, pressed state and reason", () => {
    const execute = vi.fn();
    const state = { kind: "catalogueState", running: null, disabled: null, reason: null } as unknown as Parameters<typeof buildWindowCatalogueTree>[1];
    const item = buildWindowCatalogueTree(groups, state, execute)[0]!.items![0]!;
    expect(item.icon).toBeUndefined();
    expect(item.disabled).toBe(false);
    expect((item.label as { readonly props: { readonly title: string } }).props.title).toBe("Box");
    item.onClick!(...treeDataActivation());
    expect(execute).toHaveBeenCalledWith(row.onChange);
  });
});

afterEach(cleanup);

for (const policy of fixture.policy) it("respects " + policy.utility + " in " + policy.owner + " and catalogue exclusions", () => {
  const app = { scopes: { windowCatalogue: true }, utilities: [{ id: "draw", allowsActionsWhileActive: false }, { id: "inspect", allowsActionsWhileActive: true }] };
  const onAction = vi.fn();
  const children = ["start", "undo", "redo"].map(action => ({ ...row, label: action, id: "catalogue." + action, onChange: { controllerId: "cad", action } }));
  const measures = [{ kind: "group", id: "catalogue", children: [{ ...groups[0], children }] }];
  const engagement = { controls: [{ kind: "catalogueState", disabled: ["catalogue.redo"], reason: "No changes" }] };
  const pane = windowActionPaneNode(app as never, { id: "detail" } as never, fixture.window, {
    expandedByWindowId: {}, stagedArgsByKey: {}, activeUtilityByWindowId: { [policy.owner]: policy.utility },
  }, onAction, vi.fn(), undefined, "native", "en", [], undefined, engagement as never, measures as never);
  const view = render(pane);
  for (const child of children) fireEvent.click(view.getByText(child.label));
  expect(onAction.mock.calls.map(([action]) => action.action)).toEqual(policy.allowed);
  for (const [action] of onAction.mock.calls) expect(action.provenance.windowId).toBe(fixture.window);
});
