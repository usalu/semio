import { strict as assert } from "node:assert";
import { open } from "node:fs/promises";

/** 🪪️ Waits for a single complete readiness line while the managed owner remains live. */
export async function awaitManagedOwnerLine(logPath: string, owns: () => boolean, expression: RegExp, limitMs: number): Promise<RegExpExecArray> {
  const deadline = performance.now() + limitMs;
  const buffer = Buffer.alloc(65536);
  const empty = Buffer.alloc(0);
  let offset = 0;
  let pending: Buffer | null = empty;
  for (; performance.now() < deadline; await Bun.sleep(Math.min(2000, Math.max(0, deadline - performance.now())))) {
    assert.ok(owns(), "Managed owner stopped before readiness");
    const log = await open(logPath, "r").catch((error: NodeJS.ErrnoException) => {
      if (error.code !== "ENOENT") throw error;
    });
    if (!log) continue;
    try {
      const { size } = await log.stat();
      assert.ok(size >= offset, "Managed owner log was truncated before readiness");
      let found: RegExpExecArray | null = null;
      while (offset < size && performance.now() < deadline) {
        const { bytesRead } = await log.read(buffer, 0, Math.min(buffer.length, size - offset), offset);
        assert.ok(bytesRead > 0, "Managed owner log was truncated before readiness");
        offset += bytesRead;
        const chunk = buffer.subarray(0, bytesRead);
        let start = 0;
        for (let end = chunk.indexOf(10); end !== -1; end = chunk.indexOf(10, start)) {
          if (pending && pending.length + end - start <= buffer.length) {
            const fragment = chunk.subarray(start, end);
            const bytes = pending.length ? Buffer.concat([pending, fragment]) : fragment;
            const line = bytes.toString("utf8").replace(/\r$/u, "");
            expression.lastIndex = 0;
            const match = expression.exec(line);
            assert.ok(!found || !match, "Managed readiness record appeared more than once");
            found ??= match;
          }
          pending = empty;
          start = end + 1;
        }
        if (start < bytesRead && pending) {
          pending = pending.length + bytesRead - start <= buffer.length ? Buffer.concat([pending, chunk.subarray(start)]) : null;
        }
      }
      if (found && offset === size) {
        assert.ok(owns(), "Managed owner stopped before readiness");
        return found;
      }
    } finally { await log.close(); }
  }
  throw Error(`Managed readiness timed out reading ${logPath}`);
}

