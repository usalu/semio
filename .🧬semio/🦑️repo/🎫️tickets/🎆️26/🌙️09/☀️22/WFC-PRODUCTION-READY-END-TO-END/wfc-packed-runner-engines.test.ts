import { describe, expect, test } from "bun:test";
import { join } from "node:path";

const missing = join(import.meta.dir, "🗑️generated", "missing-receipt-candidate");
const pin = "0".repeat(64);

describe("receipt-pinned runner engine arguments", () => {
  for (const script of ["wfc-packed-all-local-reopen.ts", "grid2d-packed-two-tab.ts"]) {
    for (const engine of ["chromium", "webkit", "firefox", "invalid"]) {
      test(`${script} ${engine}`, async () => {
        const child = Bun.spawn([process.execPath, join(import.meta.dir, script), missing, pin, engine, "en"], { stdout: "pipe", stderr: "pipe" });
        const [output, error, code] = await Promise.all([new Response(child.stdout).text(), new Response(child.stderr).text(), child.exited]);
        expect(code).not.toBe(0);
        if (engine === "invalid") expect(output + error).toContain("Expected chromium, webkit or firefox");
        else expect(output + error).toContain("ENOENT");
      });
    }
  }
});
