/** ♻️ A retained lifetime: `retire` runs once, only after the last `release` is not followed by an `acquire` within the same task (survives StrictMode remounts). */
export function createRetainedLifetimeV1(retire: () => void): { readonly acquire: () => void; readonly release: () => void } {
  let holders = 0;
  let retired = false;
  let pending: ReturnType<typeof setTimeout> | null = null;
  return {
    acquire: () => {
      if (pending !== null) { clearTimeout(pending); pending = null; }
      holders += 1;
    },
    release: () => {
      holders = Math.max(0, holders - 1);
      if (holders > 0 || retired) return;
      pending = setTimeout(() => {
        pending = null;
        if (holders > 0 || retired) return;
        retired = true;
        retire();
      }, 0);
    },
  };
}
