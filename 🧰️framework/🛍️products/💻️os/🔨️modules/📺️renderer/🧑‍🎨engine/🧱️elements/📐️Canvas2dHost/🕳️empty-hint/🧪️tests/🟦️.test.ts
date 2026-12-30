import { describe, expect, it } from "vitest";
import fixture from "./🔣️.json";
import { canvasHasEmptyHintV1 } from "../🟦️.tsx";

describe("empty canvas hint", () => {
  for (const row of fixture) it(row.layers, () => expect(canvasHasEmptyHintV1(row.layers)).toBe(row.empty));
});
