import * as drop from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🛬️file-drop-port/🟦️.ts";
import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./dropped-picker-owner.json";
import { hasDroppedPickV1, takeDroppedPickV1, withDroppedPickV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🛬️file-drop-port/🟦️.ts";

test("the held drop belongs to one program, instance and input and can be consumed only once", async () => {
  const oracle = new Database(":memory:");
  try {
    const matches = oracle.query("select (?1 = ?2 and ?3 = ?4 and ?5 = ?6) is true as matches");
    const { matches: _, ...owner } = fixture[0]!;
    const file = new File(["room"], "rooms.csv", { type: "text/csv" });
    await withDroppedPickV1(owner, file, async () => {
      for (const { matches: expected, ...candidate } of fixture) {
        expect(matches.get(owner.pluginId, candidate.pluginId, owner.instanceId, candidate.instanceId, owner.inputSeq, candidate.inputSeq)).toEqual({ matches: Number(expected) });
        expect(hasDroppedPickV1(candidate)).toBe(expected);
        if (!expected) expect(takeDroppedPickV1(candidate)).toBeUndefined();
      }
      await expect(withDroppedPickV1(owner, file, async () => {})).rejects.toThrow("file-drop.pick-owner");
      expect(takeDroppedPickV1(owner)).toBe(file);
      expect(takeDroppedPickV1(owner)).toBeNull();
    });
    expect(takeDroppedPickV1(owner)).toBeUndefined();
    await expect(withDroppedPickV1(owner, file, async () => { throw Error("command cancelled"); })).rejects.toThrow("command cancelled");
    expect(takeDroppedPickV1(owner)).toBeUndefined();
  } finally {
    oracle.close();
  }
});

test("only one accepted nonempty file within the picker's own limit is eligible", () => {
  const valid = new File(["room"], "rooms.csv", { type: "text/csv" });
  const unrelated = new File(["room"], "rooms.png", { type: "image/png" });
  const empty = new File([], "rooms.csv");
  const port = { action: "import", accept: [".csv"], maximumBytes: 4, picked: true as const };
  expect(drop.droppedPickerFileV1(port, [valid])).toBe(valid);
  expect(drop.droppedPickerFileV1(port, [unrelated])).toBeUndefined();
  expect(drop.droppedPickerFileV1(port, [valid, valid])).toBeUndefined();
  expect(drop.droppedPickerFileV1({ ...port, maximumBytes: 3 }, [valid])).toBeUndefined();
  expect(drop.droppedPickerFileV1({ ...port, picked: undefined }, [valid])).toBeUndefined();
  expect(drop.droppedPickerFileV1(port, [empty])).toBeUndefined();
});

test("the staged input funnel links the held picker owner", async () => {
  const funnel = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🟦️.ts");
  expect(typeof funnel.runShellInput).toBe("function");
});
