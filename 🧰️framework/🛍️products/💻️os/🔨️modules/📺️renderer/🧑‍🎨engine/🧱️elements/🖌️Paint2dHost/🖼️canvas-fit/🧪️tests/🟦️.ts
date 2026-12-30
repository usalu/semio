/** 🖼️ Which document changes make a surface frame its canvas by itself. */
import { expect, test } from "vitest";
import { paint2dFrameV1, paint2dNeedsFitV1 } from "../🟦️.ts";
import law from "./🔣️.json" with { type: "json" };

const frame = (row: { readonly canvas: number[]; readonly layers: number } | null) => paint2dFrameV1(row === null ? undefined : JSON.stringify({ canvas: { width: row.canvas[0], height: row.canvas[1] }, layers: Array.from({ length: row.layers }, (_, id) => ({ id })) }));

for (const row of law.cases) test(row.name, () => {
  expect(paint2dNeedsFitV1(frame(row.previous), frame(row.next))).toBe(row.fit);
});
