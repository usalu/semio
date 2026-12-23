/** ♻️ A retained lifetime: `retire` runs once, only after the last `release` is not followed by an `acquire` within the same task (survives StrictMode remounts). */
export function createRetainedLifetimeV1(retire: () => void): { readonly acquire: () => void; readonly release: () => void } {
  let holders = 0;
  let retired = false;
  let generation = 0;
  return {
    acquire: () => {
      generation += 1;
      holders += 1;
    },
    release: () => {
      holders = Math.max(0, holders - 1);
      if (holders > 0 || retired) return;
      const released = ++generation;
      queueMicrotask(() => {
        if (released !== generation || retired) return;
        retired = true;
        retire();
      });
    },
  };
}
