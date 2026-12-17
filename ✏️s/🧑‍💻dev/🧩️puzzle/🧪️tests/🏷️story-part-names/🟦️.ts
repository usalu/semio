import { describe, expect, it } from "bun:test";
import { storyPartNameV1 } from "../../📖️stories/🏷️part-names/🟦️.ts";
import fixture from "../🧫️fixtures/🏷️story-part-names/🔣️.json";

describe("🏷️ story part names", () => {
  it.each(fixture.cases)("names $part.id as $name", ({ part, name }) => { expect(storyPartNameV1(part)).toBe(name); });
});
