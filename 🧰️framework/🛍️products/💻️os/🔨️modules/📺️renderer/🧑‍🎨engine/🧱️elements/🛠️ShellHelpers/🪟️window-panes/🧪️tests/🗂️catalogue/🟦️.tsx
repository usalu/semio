/** 🗂️ A catalogue row is read with every optional field sent as null, as the guest may serialize it. */
// @vitest-environment jsdom
import { describe, expect, it, vi } from "vitest";
import { buildWindowCatalogueTree } from "../../🟦️.tsx";

const row = { kind: "toggle", id: "catalogue.box", label: "Box", text: null, iconId: null, pressed: null, onChange: { controllerId: "cad", action: "start" } };
const groups = [{ kind: "group", id: "draw", label: "Draw", children: [row] }] as unknown as Parameters<typeof buildWindowCatalogueTree>[0];

describe("window catalogue rows", () => {
  it("accepts null chord, icon, pressed state and reason", () => {
    const execute = vi.fn();
    const state = { kind: "catalogueState", running: null, disabled: null, reason: null } as unknown as Parameters<typeof buildWindowCatalogueTree>[1];
    const item = buildWindowCatalogueTree(groups, state, execute)[0]!.items[0]!;
    expect(item.icon).toBeUndefined();
    expect(item.disabled).toBe(false);
    expect((item.label as { readonly props: { readonly title: string } }).props.title).toBe("Box");
    item.onClick!(undefined as never);
    expect(execute).toHaveBeenCalledWith(row.onChange);
  });
});
