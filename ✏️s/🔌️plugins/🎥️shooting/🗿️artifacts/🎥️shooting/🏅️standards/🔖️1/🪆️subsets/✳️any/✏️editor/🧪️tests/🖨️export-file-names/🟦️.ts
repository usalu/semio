/** 📛️ Checks the shared export file names against Node's independent Windows and POSIX path rules. */
import { expect, test } from "bun:test";
import { posix, win32 } from "node:path";
import fixture from "../🧫️fixtures/🧫️export-file-names/🔣️.json";

for (const sample of fixture) {
  test("export file names: " + sample.case, () => {
    expect(sample.files.length).toBe(sample.shots.length);
    expect(new Set(sample.files.map((file) => file.toLowerCase())).size).toBe(sample.files.length);
    sample.files.forEach((file, index) => {
      expect(win32.basename(file)).toBe(file);
      expect(posix.basename(file)).toBe(file);
      expect(win32.parse(file).ext).toBe("." + sample.shots[index]![2]);
      expect(file).not.toMatch(/[<>:"|?*\u0000-\u001f]|^[ .]|[ .]$|^(con|prn|aux|nul|com\d|lpt\d)(\.|$)/i);
      expect(Buffer.byteLength(file, "utf8")).toBeLessThanOrEqual(255);
    });
  });
}
