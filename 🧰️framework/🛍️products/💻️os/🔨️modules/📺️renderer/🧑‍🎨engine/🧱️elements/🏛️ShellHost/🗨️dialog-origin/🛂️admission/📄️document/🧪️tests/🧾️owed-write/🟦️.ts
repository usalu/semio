/** 🧾️ Unsaved from the moment a write is owed until the store holds exactly that state; a loaded document is written at once. */
// @vitest-environment jsdom
import { describe, expect, it } from "vitest";
import { FolderArchivePersistenceV1, personInputSinceV1 } from "../../🟦️.ts";
import { deriveSavedStateV1 } from "../../../../../../🛠️ShellHelpers/💾️saved-state/🟦️.ts";
import { shownSyncStatusV1 } from "../../../../../../🛠️ShellHelpers/💾️saved-state/📏️document-size/🟦️.ts";

const settle = async () => { for (let turn = 0; turn < 20; turn++) await Promise.resolve(); };

describe("a document write the store does not hold yet", () => {
  it("shows the document as unsaved although no mutation is pending, until the store holds the last one sent", async () => {
    let posts = 0;
    const persistence = new FolderArchivePersistenceV1(async () => new Uint8Array([++posts]), { now: () => 0, wait: async () => {} });
    const saved = () => deriveSavedStateV1(shownSyncStatusV1({ persisted: true, pendingMutations: 0 } as never, false, persistence.owing)).kind;
    expect(saved()).toBe("saved");
    void persistence.published();
    expect(saved()).toBe("unsaved");
    await settle();
    void persistence.published();
    await settle();
    persistence.held(new Uint8Array([1]));
    expect([posts, saved()]).toEqual([2, "unsaved"]);
    persistence.held(new Uint8Array([2]));
    expect(saved()).toBe("saved");
  });

  it("is saved although the store skipped a write a newer one replaced", async () => {
    let posts = 0;
    const persistence = new FolderArchivePersistenceV1(async () => new Uint8Array([++posts]), { now: () => 0, wait: async () => {} });
    for (let edit = 0; edit < 3; edit++) {
      void persistence.published();
      await settle();
    }
    persistence.held(new Uint8Array([posts]));
    expect(persistence.owing).toBe(false);
  });

  it("is saved by an explicit save that replaced the lane's write", async () => {
    const persistence = new FolderArchivePersistenceV1(async () => new Uint8Array([1]), { now: () => 0, wait: async () => {} });
    void persistence.published();
    await settle();
    persistence.posted(new Uint8Array([9]));
    persistence.held(new Uint8Array([9]));
    expect(persistence.owing).toBe(false);
  });

  it("owes nothing for what was published over a read it then loaded instead", async () => {
    const persistence = new FolderArchivePersistenceV1(async () => new Uint8Array([1]), { now: () => 0, wait: async () => {} });
    persistence.suspend();
    void persistence.published();
    await settle();
    persistence.forget();
    await persistence.resume();
    expect(persistence.owing).toBe(false);
  });

  it("is called not saved, not saving for ever, when the write does not come about", async () => {
    const persistence = new FolderArchivePersistenceV1(async () => { throw new Error("refused"); }, { now: () => 0, wait: async () => {} }, () => new Promise(() => {}));
    await persistence.published().catch(() => {});
    const status = shownSyncStatusV1({ persisted: true, pendingMutations: 0 } as never, false, persistence.owing, persistence.stalled);
    expect([persistence.stalled, status.writeFailure?.code]).toEqual([true, "write-not-confirmed"]);
  });

  it("writes at once after a whole load, however long the save before took", async () => {
    let at = 0;
    const waits: number[] = [];
    const persistence = new FolderArchivePersistenceV1(async () => ((at += 5_000), new Uint8Array([1])), { now: () => at, wait: async (ms) => void waits.push(ms) });
    await persistence.published();
    persistence.suspend();
    void persistence.published();
    await settle();
    waits.length = 0;
    await persistence.resume();
    expect(waits).toEqual([]);
  });
});

describe("a document another tab hands over", () => {
  it("has nothing of the person's until a key or a pointer is pressed after it was opened", () => {
    window.dispatchEvent(new Event("pointerdown"));
    const persistence = new FolderArchivePersistenceV1(async () => {});
    expect(personInputSinceV1(persistence.openedAt)).toBe(false);
    window.dispatchEvent(new Event("keydown"));
    expect(personInputSinceV1(persistence.openedAt)).toBe(true);
  });
});
