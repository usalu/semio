// 🧪️ Example `additive-build-volume` — the asset and its committed outcome, recomputed with three.js.

import { describe, expect, it } from "bun:test";
import { readFileSync } from "node:fs";

import outcome from "../🧫️fixtures/🧩️example/🔣️.json";
import { id, seed } from "../../🟦️.ts";
import { checkExample } from "../../../🧪️tests/🧰️support/🟦️.ts";

describe("additive-build-volume", () => {
  it("has a valid layout and matches its committed outcome", () => {
    const asset = readFileSync(new URL("../../🖼️assets/🖨️additive-build-volume/🗣️.dsl.semio", import.meta.url), "utf8");
    expect(outcome.example).toBe(id);
    expect(outcome.seed).toBe(seed);
    checkExample(asset, outcome);
  });
});
