import { expect, spyOn, test } from "bun:test";
import { coerceTurnResult } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🪝️wire-codec/🟦️.ts";

test("decodes normal actor effects without logging per turn", () => {
  const effects = [{ tag: "send-message", val: [] }, { tag: "dispatch-action", val: [] }];
  const output = spyOn(console, "warn").mockImplementation(() => {});
  try {
    expect(coerceTurnResult({ effects }).effects).toEqual(effects);
    expect(output).not.toHaveBeenCalled();
  } finally {
    output.mockRestore();
  }
});
