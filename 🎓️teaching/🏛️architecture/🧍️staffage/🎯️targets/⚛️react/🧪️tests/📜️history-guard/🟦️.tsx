import { act, renderHook } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { ArchiveStore, INITIAL_STATE, memoryStorage, type Playground } from "../../🔨️modules/💾️persistence/🟦️.ts";
import { useHistory } from "../../🔨️modules/🧪️playground/📜️history/🟦️.ts";

const views = ["dark-line"] as const;

describe("guarded playground history", () => {
  it("blocks a local undo when another tab changed the scene", () => {
    const storage = memoryStorage(), a = new ArchiveStore(storage, views), b = new ArchiveStore(storage, views);
    const hook = renderHook(() => useHistory(() => a.getSnapshot().playground, (next: Playground, expected: Playground) => a.dispatch({ type: "playground-replaced", playground: next, expected })));
    act(() => { const finish = hook.result.current.record(); a.dispatch({ type: "playground-configured", patch: { scale: 75 } }); finish(); });
    act(() => { b.reload(); b.dispatch({ type: "playground-configured", patch: { scale: 50 } }); a.reload(); hook.rerender(); });
    expect(hook.result.current.canUndo).toBe(false);
    expect(hook.result.current.blocked).toBe(true);
    act(() => hook.result.current.undo());
    expect(a.getSnapshot().playground.scale).toBe(50);
  });

  it("rejects a stale replacement in the authoritative journal", () => {
    const storage = memoryStorage(), a = new ArchiveStore(storage, views), b = new ArchiveStore(storage, views);
    const expected = a.getSnapshot().playground;
    b.dispatch({ type: "playground-configured", patch: { scale: 50 } });
    a.dispatch({ type: "playground-replaced", playground: INITIAL_STATE.playground, expected });
    a.reload();
    expect(a.getSnapshot().playground.scale).toBe(50);
  });
  it("replays several local transitions and ignores preference changes and no-ops", () => {
    const storage = memoryStorage(), a = new ArchiveStore(storage, views), b = new ArchiveStore(storage, views);
    const hook = renderHook(() => useHistory(() => a.getSnapshot().playground, (next: Playground, expected: Playground) => a.dispatch({ type: "playground-replaced", playground: next, expected })));
    act(() => { const finish = hook.result.current.record(); a.dispatch({ type: "playground-configured", patch: { scale: 75 } }); finish(); });
    act(() => { const finish = hook.result.current.record(); a.dispatch({ type: "playground-configured", patch: { scale: 50 } }); finish(); });
    act(() => { const finish = hook.result.current.record(); a.dispatch({ type: "playground-configured", patch: { scale: 50 } }); finish(); });
    act(() => { b.reload(); b.dispatch({ type: "preferences-changed", patch: { playful: false } }); a.reload(); hook.rerender(); });
    expect(hook.result.current.canUndo).toBe(true);
    act(() => hook.result.current.undo());
    expect(a.getSnapshot().playground.scale).toBe(75);
    act(() => hook.result.current.undo());
    expect(a.getSnapshot().playground.scale).toBe(100);
    act(() => hook.result.current.redo());
    act(() => hook.result.current.redo());
    expect(a.getSnapshot().playground.scale).toBe(50);
    expect(a.getSnapshot().preferences.playful).toBe(false);
  });

});
