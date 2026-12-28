/** 🏷️ Every selection option group gives way to its label: it may shrink and takes the rest of the row, so the label keeps its own width. */
// @vitest-environment jsdom
import { cleanup, render, screen } from "@semio-tech/ui-react/test";
import { ShellScopeProvider, createShellScope } from "@semio-tech/ui-react";
import { afterEach, describe, expect, it } from "vitest";
import { createMemoryStoragePort } from "../../../../../../../../../../🔨️modules/🖱️ui/🔨️modules/🗄️storage-port/🟦️.ts";
import { SelectionUtilityOptions } from "../../🪛️utility-bar-options/🟦️.tsx";

afterEach(() => cleanup());

describe("selection option labels", () => {
  it("lets each option group shrink beside its label", () => {
    render(<ShellScopeProvider scope={createShellScope({ shellId: "selection-options", storage: createMemoryStoragePort(), initialLocale: "en" })}><SelectionUtilityOptions activeUtilityId="select" windowId="map" onAction={() => {}} declaredUtilityIds={["select", "selectLasso"]} /></ShellScopeProvider>);
    const groups = screen.getAllByRole("radiogroup");
    expect(groups).toHaveLength(2);
    for (const group of groups) expect(group.className.split(" ")).toEqual(expect.arrayContaining(["min-w-0", "flex-1"]));
  });
});
