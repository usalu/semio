import { describe, expect, it } from "vitest";
import { exportByteReferencesV1 } from "../🟦️.ts";

const unreadable = async (): Promise<readonly string[]> => { throw new Error("archive-byte-references.history-unavailable"); };

describe("the files an export carries", () => {
  for (const [name, whole, current, files, told] of [
    ["all of them where the history can be read", async () => ["a", "b"], unreadable, ["a", "b"], 0],
    ["the current state's where the history cannot", unreadable, async () => ["b"], ["b"], 1],
    ["none where neither can, and still exports", unreadable, unreadable, [], 1],
  ] as const) {
    it(`carries ${name}`, async () => {
      const said: string[] = [];
      expect(await exportByteReferencesV1<string>({ whole, current, tell: (sentence) => said.push(sentence.de), signal: new AbortController().signal })).toEqual(files);
      expect(said).toHaveLength(told);
    });
  }
});

describe("a listed file that is not on this device", () => {
  it("is left out of the export and named in the notice", async () => {
    const said: string[] = [];
    expect(await exportByteReferencesV1<string>({ whole: async () => ["a", "gone"], current: unreadable, tell: (sentence) => said.push(sentence.en), signal: new AbortController().signal, present: async (file) => file !== "gone" })).toEqual(["a"]);
    expect(said[0]).toContain("gone");
  });
});
