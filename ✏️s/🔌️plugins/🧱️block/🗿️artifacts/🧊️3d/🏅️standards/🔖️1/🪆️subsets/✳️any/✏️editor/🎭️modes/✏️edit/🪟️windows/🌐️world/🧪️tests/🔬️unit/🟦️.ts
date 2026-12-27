import { expect, test } from "bun:test";
import { matches } from "lodash-es";
import cases from "./🔣️preview.json";

test("hover preview belongs to the surface brush", () => {
  const visible = matches({ utility: "surfaceBrush", hover: true });
  for (const row of cases) expect(visible(row)).toBe(row.visible);
});
