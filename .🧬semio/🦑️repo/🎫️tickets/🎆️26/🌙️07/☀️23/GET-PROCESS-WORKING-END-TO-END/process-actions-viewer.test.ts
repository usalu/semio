import { readFileSync } from "node:fs";
import { expect, test } from "bun:test";

test("Viewer passive input scenario keeps later document actions intact", () => {
  const rows = JSON.parse(readFileSync(new URL("./process-actions-viewer.json", import.meta.url), "utf8")) as { name: string; js?: string; input?: string; keys?: string[] }[];
  const at = (prefix: string) => rows.findIndex(row => row.name.startsWith(prefix));
  const order = ["V3a ", "V3b ", "V3c ", "V3d ", "V3e ", "V4 ", "V8 ", "V11a ", "V11b ", "V12 ", "V17 ", "V20 "].map(at);
  expect(order.every((index, i) => index >= 0 && (i === 0 || index > order[i - 1]!))).toBe(true);
  for (const row of rows) for (const source of [row.js, row.input]) if (source) expect(() => new Function(`return (${source})`)).not.toThrow();
  const joined = rows.slice(order[0], order[4]! + 1).map(row => row.js ?? "").join("\n");
  for (const evidence of ["isTrusted", "workpieceHoverPoint", "selectionJson", "instancesJson", "meshesJson", "viewportCameraJson", "dropped action", "button===1", "camera.position"]) expect(joined).toContain(evidence);
  expect(rows[order[1]!]!.input).toContain("__vp.primary");
  expect(rows[order[3]!]!.input).toContain("__vp.orbit");
  expect(rows[order[6]!]!.js).toContain("h.json(d.steps)===h.json(b.steps)");
  expect(rows[order[7]!]!.keys).toContain("Mod+c");
});
