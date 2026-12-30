/** 📚️ Replacing a document where the browser library keeps them: no question while it is or can be stored, the question only where storing fails, and never an empty name. */
import { describe, expect, it } from "vitest";
import { librarySupersedeTargetV1, SupersedeGateV1 } from "../../🚧️supersede/🟦️.ts";
import { namedLocalDocumentsV1, unnamedAsUntitledV1, currentDocumentNameV1 } from "../../../../🏛️ShellHost/🗂️local-documents/🟦️.ts";

async function replace(options: { stored: boolean; storable: boolean }) {
  let stored = options.stored;
  const gate = new SupersedeGateV1(), asked: (string | null)[] = [];
  gate.subscribe(() => {
    const prompt = gate.current();
    if (prompt === null) return;
    asked.push(prompt.saveFile === undefined ? "the save question" : prompt.name);
    queueMicrotask(() => prompt.answer("cancel"));
  });
  gate.naming(unnamedAsUntitledV1("", "Untitled"));
  gate.connect({ capture: () => librarySupersedeTargetV1({ alive: () => true, stored: () => stored, store: async () => { stored ||= options.storable; }, wait: async () => {}, saveFile: async () => true }) });
  return { allowed: await gate.allow(), asked };
}

describe("replacing a document in the browser library", () => {
  it("asks nothing after an edit that can be stored", async () => {
    expect(await replace({ stored: false, storable: true })).toEqual({ allowed: true, asked: [] });
    expect(await replace({ stored: true, storable: false })).toEqual({ allowed: true, asked: [] });
  });

  it("asks, with a file as the way out and a name, only where storing fails", async () => {
    expect(await replace({ stored: false, storable: false })).toEqual({ allowed: false, asked: ["Untitled"] });
  });

  it("does not start a store when cancellation was already observed", async () => {
    const controller = new AbortController();
    controller.abort();
    let stores = 0;
    const target = librarySupersedeTargetV1({
      alive: () => true,
      stored: () => false,
      store: async () => { stores++; },
      wait: async () => {},
      saveFile: async () => true,
    });
    expect(await target.save(controller.signal)).toBe("failed");
    expect(stores).toBe(0);
  });

  it("never shows an unnamed document as empty", () => {
    expect([unnamedAsUntitledV1("", "Unbenannt"), unnamedAsUntitledV1("House", "Unbenannt"), unnamedAsUntitledV1(null, "Unbenannt")]).toEqual(["Unbenannt", "House", null]);
    expect(namedLocalDocumentsV1([{ name: "" }], "Untitled")[0]!.name).toBe("Untitled");
    expect(currentDocumentNameV1([{ documentId: "a", name: "" }], "a", "Untitled")).toBe("Untitled");
  });
});
