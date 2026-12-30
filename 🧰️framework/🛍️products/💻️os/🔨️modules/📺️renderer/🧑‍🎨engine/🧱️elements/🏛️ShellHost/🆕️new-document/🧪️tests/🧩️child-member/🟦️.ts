/** 🧩️ A document with a child member: New is the program's own switch to the empty one, never an archive built by hand; an untouched document that cannot be merged is loaded without a recovered copy. */
import { describe, expect, it } from "vitest";
import { newDocumentBySwitchV1 } from "../../🟦️.ts";
import { recoverOnlyChangedV1 } from "../../../🗨️dialog-origin/🛂️admission/📄️document/🟦️.ts";

const program = () => {
  const document = { parent: "example", members: ["catalog"] };
  const stored: (typeof document)[] = [];
  const switchToEmpty = async () => {
    stored.push({ ...document });
    document.parent = "";
    stored.push({ ...document });
    return { kind: "applied" };
  };
  return { document, stored, switchToEmpty };
};

describe("New on a document with a child member", () => {
  it("stores the program's own archive with the member, after the previous one, twice in a row too", async () => {
    const { stored, switchToEmpty } = program();
    expect(await newDocumentBySwitchV1({ library: true, examples: 1, switchToEmpty })).toBe(true);
    expect(await newDocumentBySwitchV1({ library: true, examples: 1, switchToEmpty })).toBe(true);
    expect(stored.map((archive) => [archive.parent, archive.members])).toEqual([["example", ["catalog"]], ["", ["catalog"]], ["", ["catalog"]], ["", ["catalog"]]]);
  });

  it("reports a refused switch and takes its own way only without the library or examples", async () => {
    expect(await newDocumentBySwitchV1({ library: true, examples: 1, switchToEmpty: async () => ({ kind: "refused" }) })).toBe(false);
    expect(await newDocumentBySwitchV1({ library: false, examples: 1, switchToEmpty: async () => ({ kind: "applied" }) })).toBeNull();
    expect(await newDocumentBySwitchV1({ library: true, examples: 0, switchToEmpty: async () => ({ kind: "applied" }) })).toBeNull();
  });

  it("keeps nothing apart and says nothing for an untouched document", async () => {
    let kept = 0, edits = 0;
    const recover = recoverOnlyChangedV1(() => edits, async () => ((kept += 1), () => {}));
    expect(typeof (await recover("archive"))).toBe("function");
    expect(kept).toBe(0);
    edits = 1;
    await recover("archive");
    expect(kept).toBe(1);
  });
});
