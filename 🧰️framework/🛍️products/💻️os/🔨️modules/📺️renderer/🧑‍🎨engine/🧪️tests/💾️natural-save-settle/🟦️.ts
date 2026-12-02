import { describe, expect, it } from "vitest";
import { SAVED_REVISION_CHANGED_MESSAGE, saveNewestRevisionV1 } from "../../🧱️elements/🛠️ShellHelpers/💾️natural-save-settle/🟦️.ts";

const changed = () => new Error(SAVED_REVISION_CHANGED_MESSAGE);

function documentWithSave() {
  let revision = 1;
  const saved: number[] = [];
  const attempt = (interrupt: () => void) => async () => {
    const exported = revision;
    interrupt();
    if (revision !== exported) throw changed();
    saved.push(exported);
    return exported;
  };
  return { bump: () => { revision += 1; }, saved, attempt };
}

describe("natural save settling", () => {
  it("re-exports the newest revision when a revision lands mid-save", async () => {
    const doc = documentWithSave();
    let interruptions = 0;
    const retries: number[] = [];
    const bytes = await saveNewestRevisionV1(doc.attempt(() => { if (interruptions++ < 2) doc.bump(); }), { signal: new AbortController().signal, onRetry: (round) => retries.push(round) });
    expect(bytes).toBe(3);
    expect(doc.saved).toEqual([3]);
    expect(retries).toEqual([1, 2]);
  });

  it("is bounded, and any other failure or a cancellation propagates at once", async () => {
    const doc = documentWithSave();
    await expect(saveNewestRevisionV1(doc.attempt(() => doc.bump()), { signal: new AbortController().signal, limit: 3 })).rejects.toThrow(SAVED_REVISION_CHANGED_MESSAGE);
    expect(doc.saved).toEqual([]);
    let calls = 0;
    await expect(saveNewestRevisionV1(async () => { calls += 1; throw new Error("natural-file.export-empty"); }, { signal: new AbortController().signal })).rejects.toThrow("export-empty");
    expect(calls).toBe(1);
    const controller = new AbortController();
    await expect(saveNewestRevisionV1(async () => { controller.abort(new Error("cancelled")); throw changed(); }, { signal: controller.signal })).rejects.toThrow(SAVED_REVISION_CHANGED_MESSAGE);
  });
});
