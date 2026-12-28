/** 🧪️ The pair sentence against the shared rows; the gap of two separate boxes is checked a second time with three.js `Box2.distanceToPoint`. */
import { describe, expect, test } from "bun:test";
import { Box2, Vector2 } from "three";
import rows from "../🧫️fixtures/🔣️.json";
import { pairSentence, selectedPair, type PairLayer } from "../../🟦️";

const words = {
  en: { distance: "Distance to {name}: {distances}", none: "No distance to {name}", sides: ["left {length}", "right {length}", "top {length}", "bottom {length}", "horizontal {length}", "vertical {length}"] },
  de: { distance: "Abstand zu {name}: {distances}", none: "Kein Abstand zu {name}", sides: ["links {length}", "rechts {length}", "oben {length}", "unten {length}", "waagrecht {length}", "senkrecht {length}"] },
};

describe("pair distances", () => {
  test("shared rows", () => {
    for (const row of rows) {
      const layers = row.layers as unknown as PairLayer[];
      for (const language of ["en", "de"] as const) expect(pairSentence(layers, row.selection, row.unitFactor, row.unit, words[language]), row.name).toBe(row[language]);
    }
  });
  test("a horizontal gap is the distance three.js measures", () => {
    const [first, second] = selectedPair(rows[0]!.layers as unknown as PairLayer[], rows[0]!.selection)!;
    const box = new Box2(new Vector2(first.box[0], first.box[1]), new Vector2(first.box[2], first.box[3]));
    expect(box.distanceToPoint(new Vector2(second.box[0], 5))).toBe(20);
  });
});
