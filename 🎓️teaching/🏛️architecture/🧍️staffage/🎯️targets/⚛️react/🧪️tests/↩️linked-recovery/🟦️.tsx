import { describe, expect, it } from "vitest";
import { ArchiveStore, INITIAL_STATE, memoryStorage } from "../../🔨️modules/💾️persistence/🟦️.ts";
import { JOURNAL_LIMIT } from "../../🔨️modules/💾️persistence/🗄️journal/🟦️.ts";

const views = ["dark-line"] as const;
const linked = { ...INITIAL_STATE.playground, scale: 50 };

describe("linked playground recovery", () => {
  it("captures the authoritative prior scene and retains it through compaction and reload", () => {
    const storage = memoryStorage();
    const first = new ArchiveStore(storage, views);
    first.dispatch({ type: "playground-configured", patch: { scale: 75 } });
    first.dispatch({ type: "linked-playground-accepted", playground: linked });
    for (let i = 0; i <= JOURNAL_LIMIT; i++) first.dispatch({ type: "preferences-changed", patch: { playful: i % 2 === 0 } });
    const reloaded = new ArchiveStore(storage, views).getSnapshot();
    expect(reloaded.playground.scale).toBe(50);
    expect(reloaded.linkedRecovery?.before.scale).toBe(75);
    expect(reloaded.linkedRecovery?.after.scale).toBe(50);
  });

  it("does not undo over an intervening tab's playground edits", () => {
    const storage = memoryStorage();
    const a = new ArchiveStore(storage, views), b = new ArchiveStore(storage, views);
    a.dispatch({ type: "linked-playground-accepted", playground: linked });
    b.reload();
    b.dispatch({ type: "playground-configured", patch: { scale: 25 } });
    a.dispatch({ type: "linked-playground-undone", expected: linked });
    a.reload();
    expect(a.getSnapshot().playground.scale).toBe(25);
    expect(a.getSnapshot().linkedRecovery?.before.scale).toBe(100);
  });
  it("undoes and redoes across sanitized property order", () => {
    const storage = memoryStorage();
    const first = new ArchiveStore(storage, views);
    first.dispatch({ type: "linked-playground-accepted", playground: linked });
    const reopened = new ArchiveStore(storage, views);
    reopened.dispatch({ type: "linked-playground-undone", expected: reopened.getSnapshot().playground });
    expect(reopened.getSnapshot().playground).toEqual(INITIAL_STATE.playground);
    reopened.dispatch({ type: "linked-playground-redone", expected: reopened.getSnapshot().playground });
    expect(reopened.getSnapshot().playground).toEqual(linked);
  });

});
