/** 🚦 Waits for the ready marker or the shell's terminal primary boot failure. */
export async function waitForShellBoot({ waitForReady, records, since = 0, timeout = 180000, now = Date.now }) {
  const deadline = now() + timeout;
  for (;;) {
    const failure = records.slice(since).find(row => row.kind === "error" && /^Framework OS boot failed(?:\s|$)/u.test(row.text));
    if (failure) throw new Error("Terminal shell boot failure: " + failure.text);
    const remaining = deadline - now();
    if (remaining <= 0) throw new Error("Shell ready marker not observed within " + timeout + " ms");
    if (await waitForReady(Math.min(remaining, 500))) {
      const late = records.slice(since).find(row => row.kind === "error" && /^Framework OS boot failed(?:\s|$)/u.test(row.text));
      if (late) throw new Error("Terminal shell boot failure: " + late.text);
      return;
    }
  }
}
