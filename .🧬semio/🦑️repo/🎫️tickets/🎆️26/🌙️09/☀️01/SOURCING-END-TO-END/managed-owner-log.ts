import { strict as assert } from "node:assert";
import { open } from "node:fs/promises";

/** 🪪️ Waits for a single complete readiness line while the managed owner remains live. */
export async function awaitManagedOwnerLine(logPath: string, owns: () => boolean, expression: RegExp, limitMs: number): Promise<RegExpExecArray> {
  const deadline = performance.now() + limitMs;
  const buffer = Buffer.alloc(65536);
  for (; performance.now() < deadline; await Bun.sleep(2000)) {
    assert.ok(owns(), "Managed owner stopped before readiness");
    const log = await open(logPath, "r").catch((error: NodeJS.ErrnoException) => {
      if (error.code !== "ENOENT") throw error;
    });
    if (!log) continue;
    try {
      const { size } = await log.stat();
      const offset = Math.max(0, size - buffer.length);
      const { bytesRead } = await log.read(buffer, 0, Math.min(buffer.length, size), offset);
      const lines = buffer.toString("utf8", 0, bytesRead).split(/\r?\n/u).slice(offset > 0 ? 1 : 0, -1);
      const matches = lines.map(line => expression.exec(line)).filter(match => match !== null);
      assert.ok(matches.length <= 1, "Managed readiness record appeared more than once");
      if (matches[0]) return matches[0];
    } finally { await log.close(); }
  }
  throw Error(`Managed readiness timed out reading ${logPath}`);
}

