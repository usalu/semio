/** 🧩️ New stores the fresh program's own archive and its child member. */
import { describe, expect, it } from "vitest";
import { createNewDocumentV1 } from "../../🟦️.ts";
import { recoverOnlyChangedV1 } from "../../../🗨️dialog-origin/🛂️admission/📄️document/🟦️.ts";
import fixture from "./fresh.json";

describe("New on a document with a child member", () => {
  it("keeps two fresh identities and leaves the prior archive intact", async () => {
    const predecessor = structuredClone(fixture.predecessor);
    const kept: typeof fixture.successors = [];
    let active = predecessor.identity;
    for (const [index, document] of fixture.successors.entries()) {
      const expectedInstance = index + 10;
      let prepared = false;
      expect(await createNewDocumentV1({
        signal: new AbortController().signal,
        previousIdentity: active,
        create: async () => expectedInstance,
        empty: async instance => { expect(instance).toBe(expectedInstance); prepared = true; },
        identity: async instance => { expect(instance).toBe(expectedInstance); expect(prepared).toBe(true); return document.identity; },
        keep: async instance => {
          expect(instance).toBe(expectedInstance);
          kept.push(structuredClone(document));
          active = document.identity;
          return true;
        },
        destroy: async () => { throw new Error("New retired a kept document"); },
      })).toBe(true);
    }
    expect(predecessor).toEqual(fixture.predecessor);
    expect(kept).toEqual(fixture.successors);
    expect(new Set([predecessor.identity, ...kept.map(archive => archive.identity)]).size).toBe(3);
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
