import { expect, test } from "bun:test";
import { keepUnmergedV1, storeRecoveredV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧭️session/🟦️.ts";

import fixture from "./browser-recovery-store.json";

for (const [name, behavior, expected, successful] of fixture as [string, string, string[], boolean][]) {
  test(name, async () => {
    let current = behavior !== "stale";
    const calls: string[] = [];
    const result = await storeRecoveredV1({
      current: () => current,
      create: async () => { calls.push("create"); return "new-recovery"; },
      references: async (id) => {
        expect(id).toBe("new-recovery");
        calls.push("references");
        if (behavior === "reference-error") throw new Error("failed references");
        if (behavior === "retired") current = false;
        return ["fixture-blob"];
      },
      write: async (id, references) => {
        calls.push("write");
        expect(id).toBe("new-recovery");
        expect(references).toEqual(["fixture-blob"]);
        if (behavior === "retired-after-write") current = false;
        if (behavior === "quota" || behavior === "conflict") return { ok: false, reason: behavior };
        return { ok: true, revision: 1 };
      },
      discard: async (id) => { expect(id).toBe("new-recovery"); calls.push("discard"); },
    }).then(() => true, () => false);
    expect(result).toBe(successful);
    expect(calls).toEqual(expected);
  });
}

test("aborting recovery releases the cover before the outstanding input returns", async () => {
  const calls: string[] = [];
  const controller = new AbortController();
  const blocked = new Promise<Uint8Array>(() => {});
  const recovery = keepUnmergedV1({
    stored: new Uint8Array([1]), patience: 50, last: {},
    current: () => !controller.signal.aborted, signal: controller.signal,
    cover: () => { calls.push("cover"); return () => { calls.push("uncover"); }; },
    quiesce: async () => {},
    program: () => blocked,
    keep: async () => { calls.push("keep"); return "copy"; },
    told: () => calls.push("told"),
    failed: () => calls.push("failed"),
  });
  controller.abort();
  expect(await recovery).toBeNull();
  expect(calls).toEqual(["cover", "uncover"]);
});
