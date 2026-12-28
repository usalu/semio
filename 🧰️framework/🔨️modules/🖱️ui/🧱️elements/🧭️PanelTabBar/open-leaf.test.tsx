/** 📱️ A panel sheet that opens without a chosen tab shows a panel at once: the remembered one, else the first. */
import { describe, expect, it } from "vitest";
import { openPanelTabLeafPath, type PanelTabNode } from "./🟦️.tsx";

const leaf = (id: string) => ({ kind: "leaf", id, trees: [] }) as unknown as PanelTabNode;
const tabs = [{ kind: "branch", id: "command", children: [leaf("view"), leaf("transfer")] } as unknown as PanelTabNode, leaf("inspection")];

describe("open panel tab", () => {
  it("drills to a leaf, by memory first", () => {
    expect(openPanelTabLeafPath(tabs, [], {})).toEqual(["command", "view"]);
    expect(openPanelTabLeafPath(tabs, ["command"], { command: "transfer" })).toEqual(["command", "transfer"]);
    expect(openPanelTabLeafPath(tabs, ["inspection"], {})).toEqual(["inspection"]);
    expect(openPanelTabLeafPath(tabs, ["gone"], { command: "gone" })).toEqual(["command", "view"]);
    expect(openPanelTabLeafPath([], [], {})).toEqual([]);
  });
});
