/** 🧫️ The overlay records draw publishes are admitted by the framework's text overlay contract, checked with Ajv. */
import Ajv from "ajv";
import { describe, expect, it } from "vitest";
import schema from "../../../../../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎬️scene/🔤️text-overlay/🧬️schema/🔣️.json" with { type: "json" };
import { parseTextOverlay } from "../../../../../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎬️scene/🔤️text-overlay/🟦️.ts";
import corpus from "./🧫️fixtures/🔣️.json" with { type: "json" };

describe("draw text edit overlays", () => {
  it("satisfy the framework schema and parser", () => {
    const validate = new Ajv().compile(schema);
    for (const row of corpus.overlays) {
      expect(validate(row.expected), row.name).toBe(true);
      expect(parseTextOverlay(row.expected), row.name).not.toBeNull();
    }
  });
});
