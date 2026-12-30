import assert from "node:assert/strict";
import { fileURLToPath } from "node:url";
import type { AcceptanceEngineV1 } from "./playwright-engine.ts";

type BrowserCheck = Readonly<{
  engine: AcceptanceEngineV1;
  script: "verify-pages.ts" | "verify-large-checks.ts";
}>;

const checks: readonly BrowserCheck[] = [
  { engine: "chromium", script: "verify-pages.ts" },
  { engine: "webkit", script: "verify-pages.ts" },
  { engine: "firefox", script: "verify-pages.ts" },
  { engine: "chromium", script: "verify-large-checks.ts" },
];

/** 🌐️ Verifies one staged checkout in each browser before its large-result acceptance. */
export async function verifyProgrammingMatrixV1(root: string, run: (check: BrowserCheck, root: string) => Promise<void>): Promise<void> {
  for (const check of checks) await run(check, root);
}

if (import.meta.main) {
  const root = process.argv[2];
  assert.ok(root && process.argv.length === 3, "The browser matrix requires one staged Pages checkout.");
  const cancel = new AbortController();
  const stop = () => cancel.abort(new Error("Cancelled staged browser matrix."));
  process.once("SIGINT", stop);
  process.once("SIGTERM", stop);
  try {
    await verifyProgrammingMatrixV1(root, async ({ engine, script }, staged) => {
      cancel.signal.throwIfAborted();
      console.log(`Starting staged Architect ${engine} ${script}.`);
      const child = Bun.spawn(["repo", "tools", "exec", "--light", "bun", "--", "run", fileURLToPath(new URL(script, import.meta.url)), staged], {
        env: { ...process.env, SEMIO_PLAYWRIGHT_ENGINE: engine, SEMIO_PROGRAMMING_GATE: "production" },
        stdout: "inherit",
        stderr: "inherit",
        signal: cancel.signal,
      });
      assert.equal(await child.exited, 0, `Staged Architect ${engine} ${script} failed.`);
      console.log(`Passed staged Architect ${engine} ${script}.`);
    });
  } finally {
    process.off("SIGINT", stop);
    process.off("SIGTERM", stop);
  }
}
