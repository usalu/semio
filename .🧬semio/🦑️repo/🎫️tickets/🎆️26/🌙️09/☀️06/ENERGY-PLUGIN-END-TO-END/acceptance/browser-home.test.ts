import { expect, test } from "bun:test";
import cases from "./browser-home-retry.json";
import { retireBrowserHome } from "./browser-home.ts";

for (const row of cases) {
  test(row.name, async () => {
    let calls = 0;
    let failure: string | null = null;
    try {
      await retireBrowserHome(async () => {
        const code = row.errors[calls++];
        if (code) throw Object.assign(new Error(code), { code });
      });
    } catch (error) {
      failure = (error as NodeJS.ErrnoException).code ?? "unknown";
    }
    expect(calls).toBe(row.calls);
    expect(failure).toBe(row.failure);
  });
}
