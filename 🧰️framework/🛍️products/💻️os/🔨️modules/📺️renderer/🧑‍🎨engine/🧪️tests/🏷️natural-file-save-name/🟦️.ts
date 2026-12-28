import { describe, expect, it } from "vitest";
import fixture from "./🧫️fixtures/🔣️.json";
import { answerFileKeyV1, fileKeyV1, naturalFileNameV1, naturalFileSaveNameV1 } from "../../🧱️elements/🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts";

const at = new Date(Date.UTC(2026, 10, 20, 9, 8, 7));

describe("Mod+S and Mod+O are answered by the shell", () => {
  const press = (key: string, extra: Partial<{ ctrlKey: boolean; metaKey: boolean; shiftKey: boolean; altKey: boolean }> = { metaKey: true }) => ({ key, ctrlKey: false, metaKey: false, shiftKey: false, altKey: false, ...extra });
  it("saves and opens a file where the app has one, and says that all is saved where it has none", () => {
    expect([fileKeyV1(press("s"), true), fileKeyV1(press("S", { ctrlKey: true }), true), fileKeyV1(press("o"), true)]).toEqual(["save", "save", "open"]);
    expect([fileKeyV1(press("s"), false), fileKeyV1(press("o"), false)]).toEqual(["saved", null]);
    expect([fileKeyV1(press("s", {}), true), fileKeyV1(press("s", { metaKey: true, shiftKey: true }), true), fileKeyV1(press("o", { ctrlKey: true, altKey: true }), true)]).toEqual([null, null, null]);
  });
  it("prevents the browser's own answer and acts once, however long the key is held", () => {
    const done: string[] = [];
    const ports = { save: () => done.push("save"), open: () => done.push("open"), saidSaved: () => done.push("said") };
    const held = (key: string, repeat = false) => ({ ...press(key), repeat, preventDefault: () => done.push("prevented") });
    expect([answerFileKeyV1(held("s"), true, ports), answerFileKeyV1(held("s", true), true, ports), answerFileKeyV1(held("o"), true, ports), answerFileKeyV1(held("s"), false, ports), answerFileKeyV1(held("a"), true, ports)]).toEqual([true, true, true, true, false]);
    expect(done).toEqual(["prevented", "save", "prevented", "prevented", "open", "prevented", "said"]);
  });
});

describe("saved natural file names keep the original file name", () => {
  for (const row of fixture.cases) {
    it(row.id, () => {
      expect(naturalFileSaveNameV1(row.original ?? undefined, row.appId, row.extension, at)).toBe(row.expected);
    });
  }

  it("falls back to the timestamped kind name only without an original", () => {
    expect(naturalFileNameV1("s.stdio.xlsx@ecma-376/*#editor", ".xlsx", at)).toBe("xlsx-20261120T090807Z.xlsx");
  });
});
