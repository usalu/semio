import { describe, expect, it, vi } from "vitest";
import { documentContentExportV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/💾️saved-state/📏️document-size/📤️content-export/🟦️.ts";
describe("document content export", () => {
  it("localizes and checks current ownership at invocation", () => {
    let current = true;
    const save = vi.fn();
    const en = documentContentExportV1("en", () => current, save);
    const de = documentContentExportV1("de", () => current, save);
    expect(en.label).toBe("Export content");
    expect(de.label).toBe("Inhalt exportieren");
    expect(en.available()).toBe(true);
    en.run();
    current = false;
    expect(en.available()).toBe(false);
    en.run();
    expect(save).toHaveBeenCalledTimes(1);
  });
});
