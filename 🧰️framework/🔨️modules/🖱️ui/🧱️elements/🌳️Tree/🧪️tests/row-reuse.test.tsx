import * as React from "react";
import { afterEach, describe, expect, it } from "vitest";
import { cleanup, render } from "@testing-library/react";
import { Tree } from "../🟦️.tsx";
import { type TreeDataItem, type TreeDataSection } from "../📋️data/🟦️.ts";

afterEach(() => cleanup());

describe("♻️ a tree re-renders only the rows whose data object changed", () => {
  const renders = new Map<string, number>();
  const Probe = ({ id }: { readonly id: string }) => {
    renders.set(id, (renders.get(id) ?? 0) + 1);
    return <span>{id}</span>;
  };
  const item = (id: string, selected = false): TreeDataItem => ({ id, label: <Probe id={id} />, isSelected: selected });
  const section = (items: readonly TreeDataItem[]): TreeDataSection => ({ id: "s", label: "S", defaultOpen: true, items: [...items] });
  it("leaves unchanged rows alone when a sibling row changes", () => {
    const stable = ["a", "b", "c", "d"].map((id) => item(id));
    const view = render(<Tree sections={[section(stable)]} />);
    renders.clear();
    view.rerender(<Tree sections={[section([stable[0]!, stable[1]!, item("c", true), stable[3]!])]} />);
    expect([...renders.keys()]).toEqual(["c"]);
  });
});
