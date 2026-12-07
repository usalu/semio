/** 🧵️ Serializes refreshes per spawned surface while retaining the latest exact owner binding. */
import type { SpawnedAppEntry } from "../../../../🛠️ShellHelpers/📌️panel/🟦️.ts";
import type { ViewModel } from "../../../../🔌️PluginRuntime/🧷️handle-contract/🟦️.ts";

export type SpawnedRefreshSlotV1 = { spawned: SpawnedAppEntry; viewState: ViewModel; again: boolean; done: Promise<void> };

/** 🔁️ Coalesces requests without replaying a replaced program's binding. */
export function coalesceSpawnedRefreshV1(slots: Map<string, SpawnedRefreshSlotV1>, spawned: SpawnedAppEntry, viewState: ViewModel, pass: (spawned: SpawnedAppEntry, viewState: ViewModel) => Promise<void>): Promise<void> {
  const running = slots.get(spawned.id);
  if (running) {
    running.spawned = spawned;
    running.viewState = viewState;
    running.again = true;
    return running.done;
  }
  const slot: SpawnedRefreshSlotV1 = { spawned, viewState, again: false, done: Promise.resolve() };
  slot.done = Promise.resolve().then(async () => {
    try {
      do {
        slot.again = false;
        try {
          await pass(slot.spawned, slot.viewState);
        } catch (error) {
          if (!slot.again) throw error;
        }
      } while (slot.again);
    } finally {
      if (slots.get(spawned.id) === slot) slots.delete(spawned.id);
    }
  });
  slots.set(spawned.id, slot);
  return slot.done;
}
