import { describe, expect, it } from "bun:test";
import { JSDOM } from "jsdom";
import fixture from "./🧫️fixtures/🔣️.json";
import { hexColourV1 } from "../🟦️.tsx";

describe("hex color input", () => {
  const document = new JSDOM("").window.document;
  for (const row of fixture) it(row.typed || "empty", () => {
    expect(hexColourV1(row.typed)).toBe(row.colour);
    if (row.colour === null) return;
    const typed = document.createElement("span"), canonical = document.createElement("span");
    typed.style.color = "#" + row.typed.trim().replace("#", "");
    canonical.style.color = row.colour;
    expect(canonical.style.color).toBe(typed.style.color);
  });
});
