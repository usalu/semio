import { describe, expect, test } from "bun:test";
import { viewerRow } from "./wgpu-viewer-acceptance.ts";

const frame = () => [{ windowId: "table-window", nodes: [
  { key: "host::readonly-table", role: "table", depth: 0 },
  { key: "host::readonly-header", role: "row", depth: 1 },
  { key: "host.header.0", role: "columnheader", depth: 2, label: "Name" },
  { key: "host.row.fixture", role: "row", depth: 1, selected: true, rect: [1, 2, 200, 30] as [number, number, number, number] },
  { key: "host.row.fixture.cell.0", role: "cell", depth: 2, label: "Fixture" },
  { key: "host.row.fixture.cell.4", role: "cell", depth: 2, label: "2" },
] }];

describe("accepted Viewer address", () => {
  test("resolves the one matching row and its distinct name and count", () => {
    const row = viewerRow(frame(), "fixture");
    expect([row.window, row.name.label, row.count.label, row.row.selected]).toEqual(["table-window", "Fixture", "2", true]);
  });
  test("rejects missing, duplicate and out-of-frame cells", () => {
    expect(() => viewerRow(frame(), "missing")).toThrow();
    expect(() => viewerRow([...frame(), ...frame()], "fixture")).toThrow();
    const rows = frame();
    rows[0]!.nodes.splice(5, 0, { key: "outside", role: "group", depth: 0 });
    expect(() => viewerRow(rows, "fixture")).toThrow();
  });
});
