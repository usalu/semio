import { expect, test } from "bun:test";
import fixture from "./🧾️attribution.json" with { type: "json" };
import { parseTerrainOverlayDescriptor } from "../🟦️.tsx";

test("a shown elevation tile source is credited in the reader's language", () => {
  for (const row of fixture.cases) {
    const credit = parseTerrainOverlayDescriptor(JSON.stringify(row.scene), row.locale).attribution;
    expect(credit?.label ?? null, row.name).toBe(row.label);
    if (credit) expect(credit.url, row.name).toBe(new URL(row.scene.attribution?.url ?? fixture.url).href);
  }
});
